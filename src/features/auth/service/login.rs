use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use tokio_util::task::TaskTracker;

use crate::app::AppState;
use crate::features::auth::constants::{LOGIN_LOCK_DURATION, LOGIN_MAX_FAILURES, SESSION_LIFETIME};
use crate::features::auth::db::login_throttles;
use crate::features::auth::db::sessions::{self, NewSession};
use crate::features::auth::db::users::{self, LoginUser};
use crate::features::auth::error::AuthError;
use crate::features::auth::model::Credentials;
use crate::features::auth::security::password_hash::verify_password;
use crate::features::auth::security::token::generate_token;
use crate::shared::crypto;

pub(crate) async fn login(state: &AppState, credentials: Credentials) -> Result<String, AuthError> {
    let Credentials { email, password } = credentials;
    let now = state.clock.now();
    let email_hmac = crypto::hmac(&state.config.data_hmac_key, email.as_str());

    let attempt = LoginAttempt::reserve(state, email_hmac, now)
        .await?
        .ok_or(AuthError::LoginLocked)?;
    let user = {
        let mut conn = state.db.acquire().await?;
        users::find_login_user_by_email_hmac(&mut conn, &attempt.email_hmac).await?
    };

    let password_hash = user.as_ref().map(|user| user.password_hash.clone());
    let password_matches = verify_password(&state.cpu_limiter, password, password_hash).await?;
    let Some(user) = user.filter(|_| password_matches) else {
        return Err(attempt.count());
    };
    if user.email_verified_at.is_none() {
        return Err(AuthError::EmailNotVerified);
    }

    let mut tx = state.db.begin().await?;
    let Some(token) = start_session(&mut tx, &user, &attempt.email_hmac, now).await? else {
        return Err(attempt.count());
    };
    tx.commit().await?;
    attempt.settle();
    Ok(token)
}

struct LoginAttempt {
    db: PgPool,
    background_tasks: TaskTracker,
    email_hmac: Vec<u8>,
    ticket: i32,
    now: DateTime<Utc>,
    settled: bool,
}

impl LoginAttempt {
    async fn reserve(
        state: &AppState,
        email_hmac: Vec<u8>,
        now: DateTime<Utc>,
    ) -> Result<Option<LoginAttempt>, AuthError> {
        let db = state.db.clone();
        let background_tasks = state.background_tasks.clone();
        let reservation = state.background_tasks.spawn(async move {
            let mut conn = db.acquire().await?;
            let ticket = login_throttles::reserve_login_attempt(
                &mut conn,
                &email_hmac,
                now,
                LOGIN_MAX_FAILURES,
                now + LOGIN_LOCK_DURATION,
            )
            .await?;
            drop(conn);
            Ok::<_, sqlx::Error>(ticket.map(|ticket| LoginAttempt {
                db,
                background_tasks,
                email_hmac,
                ticket,
                now,
                settled: false,
            }))
        });
        Ok(reservation.await??)
    }

    fn count(mut self) -> AuthError {
        self.settled = true;
        if self.ticket >= LOGIN_MAX_FAILURES {
            AuthError::LoginLocked
        } else {
            AuthError::InvalidCredentials
        }
    }

    fn settle(mut self) {
        self.settled = true;
    }
}

impl Drop for LoginAttempt {
    fn drop(&mut self) {
        if self.settled {
            return;
        }
        let db = self.db.clone();
        let email_hmac = std::mem::take(&mut self.email_hmac);
        let (ticket, now) = (self.ticket, self.now);
        self.background_tasks.spawn(async move {
            if let Err(error) = release(&db, &email_hmac, ticket, now).await {
                tracing::error!(%error, "login attempt was not released");
            }
        });
    }
}

async fn release(
    db: &PgPool,
    email_hmac: &[u8],
    ticket: i32,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    let mut conn = db.acquire().await?;
    login_throttles::release_login_attempt(&mut conn, email_hmac, ticket, now, LOGIN_MAX_FAILURES)
        .await
}

async fn start_session(
    conn: &mut PgConnection,
    user: &LoginUser,
    email_hmac: &[u8],
    now: DateTime<Utc>,
) -> Result<Option<String>, sqlx::Error> {
    let current_hash = users::lock_user_password_hash(conn, user.id).await?;
    if current_hash != user.password_hash {
        return Ok(None);
    }
    let (token, token_hash) = generate_token();
    let session = NewSession {
        user_id: user.id,
        token_hash,
        created_at: now,
        expires_at: now + SESSION_LIFETIME,
    };
    login_throttles::reset_login_throttle(conn, email_hmac, now).await?;
    sessions::insert_session(conn, &session).await?;
    Ok(Some(token))
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;
    use crate::features::auth::db::users::NewUser;

    const EMAIL_HMAC: &[u8] = b"email-hmac";
    const VERIFIED_HASH: &str = "hash-verified-by-login";

    fn get_now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 1, 15, 9, 0, 0).unwrap()
    }

    async fn insert_verified_user(conn: &mut PgConnection) -> LoginUser {
        let new_user = NewUser {
            email_ciphertext: vec![1],
            email_hmac: EMAIL_HMAC.to_vec(),
            password_hash: VERIFIED_HASH.to_string(),
            display_name_ciphertext: vec![2],
            created_at: get_now(),
        };
        let id: Uuid = users::insert_user_unless_email_exists(conn, &new_user)
            .await
            .unwrap()
            .unwrap();
        LoginUser {
            id,
            password_hash: VERIFIED_HASH.to_string(),
            email_verified_at: Some(get_now()),
        }
    }

    async fn count_sessions(conn: &mut PgConnection) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM sessions")
            .fetch_one(conn)
            .await
            .unwrap()
    }

    #[sqlx::test]
    async fn a_session_starts_while_the_verified_password_is_still_current(db: PgPool) {
        let mut conn = db.acquire().await.unwrap();
        let user = insert_verified_user(&mut conn).await;

        let token = start_session(&mut conn, &user, EMAIL_HMAC, get_now())
            .await
            .unwrap();

        assert!(token.is_some());
        assert_eq!(count_sessions(&mut conn).await, 1);
    }

    #[sqlx::test]
    async fn user_auth_s35_no_session_starts_after_a_reset_during_verification(db: PgPool) {
        let mut conn = db.acquire().await.unwrap();
        let user = insert_verified_user(&mut conn).await;
        users::update_user_password_after_reset(&mut conn, user.id, "hash-after-reset", get_now())
            .await
            .unwrap();

        let token = start_session(&mut conn, &user, EMAIL_HMAC, get_now())
            .await
            .unwrap();

        assert!(token.is_none());
        assert_eq!(count_sessions(&mut conn).await, 0);
    }
}
