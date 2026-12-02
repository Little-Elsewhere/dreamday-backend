use sqlx::PgConnection;
use uuid::Uuid;

use crate::auth::model::{NewEmailToken, NewUser, RegisteredUser};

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

pub async fn get_user_by_email_hmac(
    conn: &mut PgConnection,
    email_hmac: &[u8],
) -> Result<RegisteredUser, sqlx::Error> {
    sqlx::query_as!(
        RegisteredUser,
        "SELECT id, email_verified_at FROM users WHERE email_hmac = $1",
        email_hmac
    )
    .fetch_one(conn)
    .await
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
