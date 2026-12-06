use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::features::auth::constants::{EMAIL_TOKEN_LIFETIME, VERIFICATION_EMAIL_COOLDOWN};
use crate::features::auth::db::email_tokens::{self, NewEmailToken};
use crate::features::auth::model::TokenPurpose;
use crate::features::auth::security::token::generate_token;

pub(super) async fn issue_verification_token(
    conn: &mut PgConnection,
    user_id: Uuid,
    now: DateTime<Utc>,
) -> Result<String, sqlx::Error> {
    email_tokens::revoke_email_tokens(conn, user_id, TokenPurpose::VerifyEmail, now).await?;
    let (token, token_hash) = generate_token();
    let email_token = NewEmailToken {
        user_id,
        purpose: TokenPurpose::VerifyEmail,
        token_hash,
        created_at: now,
        expires_at: now + EMAIL_TOKEN_LIFETIME,
    };
    email_tokens::insert_email_token(conn, &email_token).await?;
    Ok(token)
}

pub(super) async fn reissue_verification_token(
    conn: &mut PgConnection,
    user_id: Uuid,
    now: DateTime<Utc>,
) -> Result<Option<String>, sqlx::Error> {
    let latest =
        email_tokens::find_latest_email_token_created_at(conn, user_id, TokenPurpose::VerifyEmail)
            .await?;
    if latest.is_some_and(|sent_at| now < sent_at + VERIFICATION_EMAIL_COOLDOWN) {
        return Ok(None);
    }
    issue_verification_token(conn, user_id, now).await.map(Some)
}
