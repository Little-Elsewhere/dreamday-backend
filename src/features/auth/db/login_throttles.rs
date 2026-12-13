use chrono::{DateTime, Utc};
use sqlx::PgConnection;

pub(crate) async fn reserve_login_attempt(
    conn: &mut PgConnection,
    email_hmac: &[u8],
    attempted_at: DateTime<Utc>,
    max_attempts: i32,
    lock_until: DateTime<Utc>,
) -> Result<Option<i32>, sqlx::Error> {
    sqlx::query_scalar!(
        "INSERT INTO login_throttles AS t (email_hmac, failed_count, locked_until, updated_at)
         VALUES ($1, 1, NULL, $2)
         ON CONFLICT (email_hmac) DO UPDATE SET
             failed_count = CASE WHEN t.locked_until <= $2 THEN 1 ELSE t.failed_count + 1 END,
             locked_until = CASE
                 WHEN (CASE WHEN t.locked_until <= $2 THEN 1 ELSE t.failed_count + 1 END) >= $3
                 THEN $4::timestamptz
             END,
             updated_at = $2
         WHERE t.locked_until IS NULL OR t.locked_until <= $2
         RETURNING failed_count",
        email_hmac,
        attempted_at,
        max_attempts,
        lock_until
    )
    .fetch_optional(conn)
    .await
}

pub(crate) async fn release_login_attempt(
    conn: &mut PgConnection,
    email_hmac: &[u8],
    ticket: i32,
    released_at: DateTime<Utc>,
    max_attempts: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE login_throttles SET
             failed_count = GREATEST(failed_count - 1, 0),
             locked_until = CASE WHEN $3::int < $4::int THEN locked_until END,
             updated_at = $2
         WHERE email_hmac = $1",
        email_hmac,
        released_at,
        ticket,
        max_attempts
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub(crate) async fn reset_login_throttle(
    conn: &mut PgConnection,
    email_hmac: &[u8],
    reset_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE login_throttles SET failed_count = 0, locked_until = NULL, updated_at = $2
         WHERE email_hmac = $1",
        email_hmac,
        reset_at
    )
    .execute(conn)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use chrono::{TimeDelta, TimeZone};
    use sqlx::PgPool;
    use tokio::task::JoinSet;

    use super::*;

    const EMAIL_HMAC: &[u8] = b"email-hmac";
    const MAX_ATTEMPTS: i32 = 5;
    const LOCK_DURATION: TimeDelta = TimeDelta::minutes(30);

    fn get_now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 1, 15, 9, 0, 0).unwrap()
    }

    async fn reserve(conn: &mut PgConnection, now: DateTime<Utc>) -> Option<i32> {
        reserve_login_attempt(conn, EMAIL_HMAC, now, MAX_ATTEMPTS, now + LOCK_DURATION)
            .await
            .unwrap()
    }

    #[sqlx::test]
    async fn the_sixth_attempt_is_refused_before_any_attempt_is_settled(db: PgPool) {
        let mut conn = db.acquire().await.unwrap();

        for ticket in 1..=MAX_ATTEMPTS {
            assert_eq!(reserve(&mut conn, get_now()).await, Some(ticket));
        }

        assert_eq!(reserve(&mut conn, get_now()).await, None);
    }

    #[sqlx::test]
    async fn concurrent_attempts_get_at_most_five_tickets(db: PgPool) {
        let mut attempts = JoinSet::new();
        for _ in 0..20 {
            let db = db.clone();
            attempts.spawn(async move {
                let mut conn = db.acquire().await.unwrap();
                reserve(&mut conn, get_now()).await
            });
        }

        let mut tickets = Vec::new();
        while let Some(ticket) = attempts.join_next().await {
            tickets.extend(ticket.unwrap());
        }
        tickets.sort_unstable();

        assert_eq!(tickets, (1..=MAX_ATTEMPTS).collect::<Vec<_>>());
    }

    #[sqlx::test]
    async fn attempts_count_from_one_after_the_lock_ends(db: PgPool) {
        let mut conn = db.acquire().await.unwrap();
        for _ in 1..=MAX_ATTEMPTS {
            reserve(&mut conn, get_now()).await;
        }

        let after_lock = get_now() + LOCK_DURATION + TimeDelta::seconds(1);

        assert_eq!(reserve(&mut conn, after_lock).await, Some(1));
    }

    #[sqlx::test]
    async fn releasing_the_fifth_ticket_lifts_the_lock(db: PgPool) {
        let mut conn = db.acquire().await.unwrap();
        for _ in 1..=MAX_ATTEMPTS {
            reserve(&mut conn, get_now()).await;
        }

        release_login_attempt(&mut conn, EMAIL_HMAC, MAX_ATTEMPTS, get_now(), MAX_ATTEMPTS)
            .await
            .unwrap();

        assert_eq!(reserve(&mut conn, get_now()).await, Some(MAX_ATTEMPTS));
        assert_eq!(reserve(&mut conn, get_now()).await, None);
    }

    #[sqlx::test]
    async fn user_auth_s61_releasing_an_earlier_ticket_keeps_the_lock(db: PgPool) {
        let mut conn = db.acquire().await.unwrap();
        for _ in 1..=MAX_ATTEMPTS {
            reserve(&mut conn, get_now()).await;
        }

        release_login_attempt(
            &mut conn,
            EMAIL_HMAC,
            MAX_ATTEMPTS - 1,
            get_now(),
            MAX_ATTEMPTS,
        )
        .await
        .unwrap();

        assert_eq!(reserve(&mut conn, get_now()).await, None);
    }
}
