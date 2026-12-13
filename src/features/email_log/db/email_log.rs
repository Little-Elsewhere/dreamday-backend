use chrono::{DateTime, Utc};
use sqlx::PgConnection;

use crate::features::email_log::model::EmailKind;

pub(crate) async fn find_latest_email_sent_at(
    conn: &mut PgConnection,
    recipient_hmac: &[u8],
    kind: EmailKind,
) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    sqlx::query_scalar!(
        "SELECT created_at FROM email_log
         WHERE recipient_hmac = $1 AND kind = $2
         ORDER BY created_at DESC LIMIT 1",
        recipient_hmac,
        <&str>::from(kind)
    )
    .fetch_optional(conn)
    .await
}

pub(crate) async fn insert_email_log(
    conn: &mut PgConnection,
    recipient_hmac: &[u8],
    kind: EmailKind,
    created_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO email_log (recipient_hmac, kind, created_at) VALUES ($1, $2, $3)",
        recipient_hmac,
        <&str>::from(kind),
        created_at
    )
    .execute(conn)
    .await?;
    Ok(())
}
