use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgConnection;

use crate::features::email_log::model::EmailKind;

pub(crate) async fn record_email_unless_recent(
    _conn: &mut PgConnection,
    _recipient_hmac: &[u8],
    _kind: EmailKind,
    _now: DateTime<Utc>,
    _cooldown: TimeDelta,
) -> Result<bool, sqlx::Error> {
    Ok(true)
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;
    use sqlx::PgPool;

    use super::*;

    const RECIPIENT: &[u8] = b"recipient-hmac";
    const OTHER_RECIPIENT: &[u8] = b"other-recipient-hmac";
    const COOLDOWN: TimeDelta = TimeDelta::seconds(60);

    fn get_now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 1, 15, 9, 0, 0).unwrap()
    }

    async fn record(conn: &mut PgConnection, recipient: &[u8], now: DateTime<Utc>) -> bool {
        record_email_unless_recent(conn, recipient, EmailKind::AccountExists, now, COOLDOWN)
            .await
            .unwrap()
    }

    async fn list_logged_at(conn: &mut PgConnection, recipient: &[u8]) -> Vec<DateTime<Utc>> {
        sqlx::query_scalar(
            "SELECT created_at FROM email_log
             WHERE recipient_hmac = $1 AND kind = 'account_exists' ORDER BY created_at",
        )
        .bind(recipient)
        .fetch_all(conn)
        .await
        .unwrap()
    }

    #[sqlx::test]
    async fn the_first_email_is_recorded(db: PgPool) {
        let mut conn = db.acquire().await.unwrap();

        assert!(record(&mut conn, RECIPIENT, get_now()).await);

        assert_eq!(list_logged_at(&mut conn, RECIPIENT).await, [get_now()]);
    }

    #[sqlx::test]
    async fn an_email_within_the_cooldown_is_not_recorded(db: PgPool) {
        let mut conn = db.acquire().await.unwrap();
        record(&mut conn, RECIPIENT, get_now()).await;

        let recorded = record(&mut conn, RECIPIENT, get_now() + TimeDelta::seconds(59)).await;

        assert!(!recorded);
        assert_eq!(list_logged_at(&mut conn, RECIPIENT).await, [get_now()]);
    }

    #[sqlx::test]
    async fn an_email_after_the_cooldown_is_recorded_again(db: PgPool) {
        let mut conn = db.acquire().await.unwrap();
        record(&mut conn, RECIPIENT, get_now()).await;
        let later = get_now() + COOLDOWN;

        assert!(record(&mut conn, RECIPIENT, later).await);

        assert_eq!(
            list_logged_at(&mut conn, RECIPIENT).await,
            [get_now(), later]
        );
    }

    #[sqlx::test]
    async fn another_recipient_has_its_own_cooldown(db: PgPool) {
        let mut conn = db.acquire().await.unwrap();
        record(&mut conn, RECIPIENT, get_now()).await;

        assert!(record(&mut conn, OTHER_RECIPIENT, get_now()).await);

        assert_eq!(
            list_logged_at(&mut conn, OTHER_RECIPIENT).await,
            [get_now()]
        );
    }
}
