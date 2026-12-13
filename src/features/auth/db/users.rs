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

pub(crate) struct AccountRow {
    pub(crate) id: Uuid,
    pub(crate) email_ciphertext: Vec<u8>,
    pub(crate) display_name_ciphertext: Vec<u8>,
    pub(crate) avatar_key: Option<String>,
    pub(crate) created_at: DateTime<Utc>,
}

pub(crate) struct LoginUser {
    pub(crate) id: Uuid,
    pub(crate) password_hash: String,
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
) -> Result<Option<RegisteredUser>, sqlx::Error> {
    sqlx::query_as!(
        RegisteredUser,
        "SELECT id, email_verified_at FROM users WHERE email_hmac = $1 FOR UPDATE",
        email_hmac
    )
    .fetch_optional(conn)
    .await
}

pub(crate) async fn find_login_user_by_email_hmac(
    conn: &mut PgConnection,
    email_hmac: &[u8],
) -> Result<Option<LoginUser>, sqlx::Error> {
    sqlx::query_as!(
        LoginUser,
        "SELECT id, password_hash, email_verified_at FROM users WHERE email_hmac = $1",
        email_hmac
    )
    .fetch_optional(conn)
    .await
}

pub(crate) async fn find_user_password_hash(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> Result<String, sqlx::Error> {
    sqlx::query_scalar!("SELECT password_hash FROM users WHERE id = $1", user_id)
        .fetch_one(conn)
        .await
}

pub(crate) async fn lock_user_password_hash(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> Result<String, sqlx::Error> {
    sqlx::query_scalar!(
        "SELECT password_hash FROM users WHERE id = $1 FOR UPDATE",
        user_id
    )
    .fetch_one(conn)
    .await
}

pub(crate) async fn update_user_password_after_reset(
    conn: &mut PgConnection,
    user_id: Uuid,
    password_hash: &str,
    reset_at: DateTime<Utc>,
) -> Result<Vec<u8>, sqlx::Error> {
    sqlx::query_scalar!(
        "UPDATE users SET
             password_hash = $2,
             email_verified_at = COALESCE(email_verified_at, $3),
             updated_at = $3
         WHERE id = $1
         RETURNING email_hmac",
        user_id,
        password_hash,
        reset_at
    )
    .fetch_one(conn)
    .await
}

pub(crate) async fn update_user_password(
    conn: &mut PgConnection,
    user_id: Uuid,
    password_hash: &str,
    changed_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE users SET password_hash = $2, updated_at = $3 WHERE id = $1",
        user_id,
        password_hash,
        changed_at
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub(crate) async fn get_account(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> Result<AccountRow, sqlx::Error> {
    sqlx::query_as!(
        AccountRow,
        "SELECT id, email_ciphertext, display_name_ciphertext, avatar_key, created_at
         FROM users WHERE id = $1",
        user_id
    )
    .fetch_one(conn)
    .await
}

pub(crate) async fn update_user_display_name(
    conn: &mut PgConnection,
    user_id: Uuid,
    display_name_ciphertext: &[u8],
    updated_at: DateTime<Utc>,
) -> Result<AccountRow, sqlx::Error> {
    sqlx::query_as!(
        AccountRow,
        "UPDATE users SET display_name_ciphertext = $2, updated_at = $3 WHERE id = $1
         RETURNING id, email_ciphertext, display_name_ciphertext, avatar_key, created_at",
        user_id,
        display_name_ciphertext,
        updated_at
    )
    .fetch_one(conn)
    .await
}

pub(crate) async fn lock_user_avatar_key(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar!(
        "SELECT avatar_key FROM users WHERE id = $1 FOR UPDATE",
        user_id
    )
    .fetch_one(conn)
    .await
}

pub(crate) async fn update_user_avatar_key(
    conn: &mut PgConnection,
    user_id: Uuid,
    avatar_key: Option<&str>,
    updated_at: DateTime<Utc>,
) -> Result<AccountRow, sqlx::Error> {
    sqlx::query_as!(
        AccountRow,
        "UPDATE users SET avatar_key = $2, updated_at = $3 WHERE id = $1
         RETURNING id, email_ciphertext, display_name_ciphertext, avatar_key, created_at",
        user_id,
        avatar_key,
        updated_at
    )
    .fetch_one(conn)
    .await
}

pub(crate) async fn update_user_email_verified_at(
    conn: &mut PgConnection,
    user_id: Uuid,
    verified_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE users SET email_verified_at = $2, updated_at = $2 WHERE id = $1",
        user_id,
        verified_at
    )
    .execute(conn)
    .await?;
    Ok(())
}
