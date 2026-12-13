use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::features::auth::model::TokenPurpose;

pub(crate) struct NewEmailToken {
    pub(crate) user_id: Uuid,
    pub(crate) purpose: TokenPurpose,
    pub(crate) token_hash: Vec<u8>,
    pub(crate) created_at: DateTime<Utc>,
    pub(crate) expires_at: DateTime<Utc>,
}

pub(crate) struct EmailToken {
    pub(crate) id: Uuid,
    pub(crate) user_id: Uuid,
    pub(crate) expires_at: DateTime<Utc>,
    pub(crate) consumed_at: Option<DateTime<Utc>>,
    pub(crate) revoked_at: Option<DateTime<Utc>>,
}

pub(crate) async fn revoke_email_tokens(
    conn: &mut PgConnection,
    user_id: Uuid,
    purpose: TokenPurpose,
    revoked_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE email_tokens SET revoked_at = $3
         WHERE user_id = $1 AND purpose = $2 AND consumed_at IS NULL AND revoked_at IS NULL",
        user_id,
        purpose.as_str(),
        revoked_at
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub(crate) async fn insert_email_token(
    conn: &mut PgConnection,
    token: &NewEmailToken,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO email_tokens (user_id, purpose, token_hash, created_at, expires_at)
         VALUES ($1, $2, $3, $4, $5)",
        token.user_id,
        token.purpose.as_str(),
        token.token_hash,
        token.created_at,
        token.expires_at
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub(crate) async fn find_latest_email_token_created_at(
    conn: &mut PgConnection,
    user_id: Uuid,
    purpose: TokenPurpose,
) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    sqlx::query_scalar!(
        "SELECT created_at FROM email_tokens
         WHERE user_id = $1 AND purpose = $2
         ORDER BY created_at DESC
         LIMIT 1",
        user_id,
        purpose.as_str()
    )
    .fetch_optional(conn)
    .await
}

pub(crate) async fn find_open_email_token_expiry(
    conn: &mut PgConnection,
    token_hash: &[u8],
    purpose: TokenPurpose,
) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    sqlx::query_scalar!(
        "SELECT expires_at FROM email_tokens
         WHERE token_hash = $1 AND purpose = $2 AND consumed_at IS NULL AND revoked_at IS NULL",
        token_hash,
        purpose.as_str()
    )
    .fetch_optional(conn)
    .await
}

pub(crate) async fn lock_email_token_by_hash(
    conn: &mut PgConnection,
    token_hash: &[u8],
    purpose: TokenPurpose,
) -> Result<Option<EmailToken>, sqlx::Error> {
    sqlx::query_as!(
        EmailToken,
        "SELECT id, user_id, expires_at, consumed_at, revoked_at FROM email_tokens
         WHERE token_hash = $1 AND purpose = $2
         FOR UPDATE",
        token_hash,
        purpose.as_str()
    )
    .fetch_optional(conn)
    .await
}

pub(crate) async fn consume_email_token(
    conn: &mut PgConnection,
    id: Uuid,
    consumed_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE email_tokens SET consumed_at = $2 WHERE id = $1",
        id,
        consumed_at
    )
    .execute(conn)
    .await?;
    Ok(())
}
