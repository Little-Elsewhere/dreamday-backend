use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

pub(crate) struct NewSession {
    pub(crate) user_id: Uuid,
    pub(crate) token_hash: Vec<u8>,
    pub(crate) created_at: DateTime<Utc>,
    pub(crate) expires_at: DateTime<Utc>,
}

pub(crate) async fn insert_session(
    conn: &mut PgConnection,
    session: &NewSession,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO sessions (user_id, token_hash, created_at, last_used_at, expires_at)
         VALUES ($1, $2, $3, $3, $4)",
        session.user_id,
        session.token_hash,
        session.created_at,
        session.expires_at
    )
    .execute(conn)
    .await?;
    Ok(())
}
