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

pub(crate) struct ActiveSession {
    pub(crate) id: Uuid,
    pub(crate) user_id: Uuid,
}

pub(crate) async fn update_active_session_use(
    conn: &mut PgConnection,
    token_hash: &[u8],
    used_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
) -> Result<Option<ActiveSession>, sqlx::Error> {
    sqlx::query_as!(
        ActiveSession,
        "UPDATE sessions SET last_used_at = $2, expires_at = $3
         WHERE token_hash = $1 AND revoked_at IS NULL AND expires_at > $2
         RETURNING id, user_id",
        token_hash,
        used_at,
        expires_at
    )
    .fetch_optional(conn)
    .await
}

pub(crate) async fn revoke_user_sessions(
    conn: &mut PgConnection,
    user_id: Uuid,
    revoked_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE sessions SET revoked_at = $2 WHERE user_id = $1 AND revoked_at IS NULL",
        user_id,
        revoked_at
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub(crate) async fn revoke_other_user_sessions(
    conn: &mut PgConnection,
    user_id: Uuid,
    kept_session_id: Uuid,
    revoked_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE sessions SET revoked_at = $3
         WHERE user_id = $1 AND id <> $2 AND revoked_at IS NULL",
        user_id,
        kept_session_id,
        revoked_at
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub(crate) async fn revoke_session(
    conn: &mut PgConnection,
    session_id: Uuid,
    revoked_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE sessions SET revoked_at = $2 WHERE id = $1 AND revoked_at IS NULL",
        session_id,
        revoked_at
    )
    .execute(conn)
    .await?;
    Ok(())
}
