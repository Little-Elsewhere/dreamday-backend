use chrono::{DateTime, Utc};
use sqlx::{PgConnection, Postgres, Transaction};
use uuid::Uuid;

use crate::app::AppState;
use crate::features::auth::constants::{EMAIL_TOKEN_COOLDOWN, EMAIL_TOKEN_LIFETIME};
use crate::features::auth::db::email_tokens::{self, NewEmailToken};
use crate::features::auth::db::users::{self, RegisteredUser};
use crate::features::auth::error::AuthError;
use crate::features::auth::mail::reset_password::render_reset_password_email;
use crate::features::auth::mail::verify_email::render_verification_email;
use crate::features::auth::model::{EmailAddress, TokenPurpose};
use crate::features::auth::security::token::{generate_token, hash_token};
use crate::infra::mailer;
use crate::shared::crypto;
use crate::shared::locale::Locale;

pub(super) async fn issue_email_token(
    conn: &mut PgConnection,
    user_id: Uuid,
    purpose: TokenPurpose,
    now: DateTime<Utc>,
) -> Result<String, sqlx::Error> {
    email_tokens::revoke_email_tokens(conn, user_id, purpose, now).await?;
    let (token, token_hash) = generate_token();
    let email_token = NewEmailToken {
        user_id,
        purpose,
        token_hash,
        created_at: now,
        expires_at: now + EMAIL_TOKEN_LIFETIME,
    };
    email_tokens::insert_email_token(conn, &email_token).await?;
    Ok(token)
}

pub(super) async fn reissue_email_token(
    conn: &mut PgConnection,
    user_id: Uuid,
    purpose: TokenPurpose,
    now: DateTime<Utc>,
) -> Result<Option<String>, sqlx::Error> {
    let latest = email_tokens::find_latest_email_token_created_at(conn, user_id, purpose).await?;
    if latest.is_some_and(|sent_at| now < sent_at + EMAIL_TOKEN_COOLDOWN) {
        return Ok(None);
    }
    issue_email_token(conn, user_id, purpose, now)
        .await
        .map(Some)
}

pub(super) async fn lock_user_by_email(
    state: &AppState,
    email: &EmailAddress,
) -> Result<(Transaction<'static, Postgres>, Option<RegisteredUser>), AuthError> {
    let email_hmac = crypto::hmac(&state.config.data_hmac_key, email.as_str());
    let mut tx = state.db.begin().await?;
    let user = users::lock_user_by_email_hmac(&mut tx, &email_hmac).await?;
    Ok((tx, user))
}

pub(super) async fn send_token_email(
    state: &AppState,
    mut tx: Transaction<'_, Postgres>,
    user_id: Uuid,
    email: &EmailAddress,
    purpose: TokenPurpose,
    locale: Locale,
    now: DateTime<Utc>,
) -> Result<(), AuthError> {
    let Some(token) = reissue_email_token(&mut tx, user_id, purpose, now).await? else {
        return Ok(());
    };
    let app_url = &state.config.app_url;
    let message = match purpose {
        TokenPurpose::VerifyEmail => {
            render_verification_email(app_url, email, &token, None, locale)
        }
        TokenPurpose::ResetPassword => render_reset_password_email(app_url, email, &token, locale),
    }?;
    tx.commit().await?;

    mailer::send_in_background(&state.background_tasks, state.mailer.clone(), message);
    Ok(())
}

pub(super) fn spawn_token_email(
    state: &AppState,
    work: impl Future<Output = Result<(), AuthError>> + Send + 'static,
) {
    state.background_tasks.spawn(async move {
        if let Err(error) = work.await {
            tracing::error!(%error, "email token was not issued");
        }
    });
}

pub(super) async fn check_email_token(
    conn: &mut PgConnection,
    token: &str,
    purpose: TokenPurpose,
    now: DateTime<Utc>,
) -> Result<(), AuthError> {
    let expires_at = email_tokens::find_open_email_token_expiry(conn, &hash_token(token), purpose)
        .await?
        .ok_or(AuthError::TokenInvalid)?;
    if expires_at <= now {
        return Err(AuthError::TokenExpired);
    }
    Ok(())
}

pub(super) async fn redeem_email_token(
    conn: &mut PgConnection,
    token: &str,
    purpose: TokenPurpose,
    now: DateTime<Utc>,
) -> Result<Uuid, AuthError> {
    let email_token = email_tokens::lock_email_token_by_hash(conn, &hash_token(token), purpose)
        .await?
        .filter(|email_token| email_token.consumed_at.is_none() && email_token.revoked_at.is_none())
        .ok_or(AuthError::TokenInvalid)?;
    if email_token.expires_at <= now {
        return Err(AuthError::TokenExpired);
    }
    email_tokens::consume_email_token(conn, email_token.id, now).await?;
    Ok(email_token.user_id)
}
