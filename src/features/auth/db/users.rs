use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

pub(crate) struct NewUser {
    pub(crate) email_ciphertext: Vec<u8>,
    pub(crate) email_hmac: Vec<u8>,
    pub(crate) password_hash: String,
    pub(crate) display_name_ciphertext: Vec<u8>,
    pub(crate) created_at: DateTime<Utc>,
}

pub(crate) struct RegisteredUser {
    pub(crate) id: Uuid,
    pub(crate) email_verified_at: Option<DateTime<Utc>>,
}

pub(crate) async fn insert_user_unless_email_exists(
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

pub(crate) async fn lock_user_by_email_hmac(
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
