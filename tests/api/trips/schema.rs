use sqlx::PgPool;

async fn insert_owner(pool: &PgPool) -> sqlx::types::Uuid {
    sqlx::query_scalar(
        "INSERT INTO users (email_ciphertext, email_hmac, password_hash, display_name_ciphertext, created_at, updated_at)
         VALUES ('\\x01', '\\x02', 'hash', '\\x03', now(), now())
         RETURNING id",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn insert_trip(
    pool: &PgPool,
    start_date: &str,
    end_date: &str,
    visibility: &str,
) -> Result<(), sqlx::Error> {
    let owner_id = insert_owner(pool).await;
    sqlx::query(
        "INSERT INTO trips (owner_id, name, start_date, end_date, default_timezone, currency, visibility, created_at, updated_at)
         VALUES ($1, 'Đà Lạt', $2::date, $3::date, 'Asia/Ho_Chi_Minh', 'VND', $4, now(), now())",
    )
    .bind(owner_id)
    .bind(start_date)
    .bind(end_date)
    .bind(visibility)
    .execute(pool)
    .await
    .map(|_| ())
}

fn is_check_violation(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .is_some_and(|error| error.is_check_violation())
}

#[sqlx::test]
async fn trips_accept_a_valid_trip(pool: PgPool) {
    insert_trip(&pool, "2027-01-10", "2027-01-10", "private")
        .await
        .unwrap();
}

#[sqlx::test]
async fn trips_reject_an_end_date_before_the_start_date(pool: PgPool) {
    let error = insert_trip(&pool, "2027-01-14", "2027-01-10", "private")
        .await
        .unwrap_err();

    assert!(is_check_violation(&error));
}

#[sqlx::test]
async fn trips_reject_an_unknown_visibility(pool: PgPool) {
    let error = insert_trip(&pool, "2027-01-10", "2027-01-14", "friends")
        .await
        .unwrap_err();

    assert!(is_check_violation(&error));
}
