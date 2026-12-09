use crate::app::AppState;
use crate::features::auth::constants::{LOGIN_LOCK_DURATION, LOGIN_MAX_FAILURES, SESSION_LIFETIME};
use crate::features::auth::db::login_throttles;
use crate::features::auth::db::sessions::{self, NewSession};
use crate::features::auth::db::users;
use crate::features::auth::error::AuthError;
use crate::features::auth::model::Credentials;
use crate::features::auth::security::password_hash::verify_password;
use crate::features::auth::security::token::generate_token;
use crate::shared::crypto;

pub(crate) async fn login(state: &AppState, credentials: Credentials) -> Result<String, AuthError> {
    let Credentials { email, password } = credentials;
    let now = state.clock.now();
    let email_hmac = crypto::hmac(&state.config.data_hmac_key, email.as_str());

    let (ticket, user) = {
        let mut conn = state.db.acquire().await?;
        let ticket = login_throttles::reserve_login_attempt(
            &mut conn,
            &email_hmac,
            now,
            LOGIN_MAX_FAILURES,
            now + LOGIN_LOCK_DURATION,
        )
        .await?
        .ok_or(AuthError::LoginLocked)?;
        let user = users::find_login_user_by_email_hmac(&mut conn, &email_hmac).await?;
        (ticket, user)
    };

    let password_hash = user.as_ref().map(|user| user.password_hash.clone());
    let password_matches = verify_password(password, password_hash).await?;
    let Some(user) = user.filter(|_| password_matches) else {
        return Err(if ticket >= LOGIN_MAX_FAILURES {
            AuthError::LoginLocked
        } else {
            AuthError::InvalidCredentials
        });
    };
    if user.email_verified_at.is_none() {
        let mut conn = state.db.acquire().await?;
        login_throttles::release_login_attempt(&mut conn, &email_hmac, now, LOGIN_MAX_FAILURES)
            .await?;
        return Err(AuthError::EmailNotVerified);
    }

    let (token, token_hash) = generate_token();
    let session = NewSession {
        user_id: user.id,
        token_hash,
        created_at: now,
        expires_at: now + SESSION_LIFETIME,
    };
    let mut tx = state.db.begin().await?;
    login_throttles::reset_login_throttle(&mut tx, &email_hmac, now).await?;
    sessions::insert_session(&mut tx, &session).await?;
    tx.commit().await?;
    Ok(token)
}
