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
