use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::features::auth::model::{NewEmailToken, NewUser, RegisteredUser, TokenPurpose};

pub async fn insert_user_unless_email_exists(
    conn: &mut PgConnection,
    user: &NewUser,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar!(
        "INSERT INTO users (email_ciphertext, email_hmac, password_hash, display_name_ciphertext, created_at, updated_at)
         VALUES ($1, $2, $3, $4, $5, $5)
         ON CONFLICT (email_hmac) DO NOTHING
         RETURNING id",
        user.email_ciphertext,
        user.email_hmac,
        user.password_hash,
        user.display_name_ciphertext,
        user.created_at
    )
    .fetch_optional(conn)
    .await
}

pub async fn lock_user_by_email_hmac(
    conn: &mut PgConnection,
    email_hmac: &[u8],
) -> Result<RegisteredUser, sqlx::Error> {
    sqlx::query_as!(
        RegisteredUser,
        "SELECT id, email_verified_at FROM users WHERE email_hmac = $1 FOR UPDATE",
        email_hmac
    )
    .fetch_one(conn)
    .await
}

pub async fn revoke_email_tokens(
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

pub async fn insert_email_token(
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
