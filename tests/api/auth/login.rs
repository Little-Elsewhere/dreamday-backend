use std::time::Duration;

use axum::http::StatusCode;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use super::{assert_stored_nowhere, login, register_account, register_verified_account};
use crate::helpers;
use crate::helpers::{TestApp, TestResponse};

const PASSWORD: &str = "Dalat@2026";
const WRONG_PASSWORD: &str = "Wrong@2026";
const LOCK_DURATION: TimeDelta = TimeDelta::minutes(30);
const SESSION_LIFETIME: TimeDelta = TimeDelta::days(30);

#[derive(sqlx::FromRow)]
struct SessionRow {
    user_id: Uuid,
    token_hash: Vec<u8>,
    created_at: DateTime<Utc>,
    last_used_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    revoked_at: Option<DateTime<Utc>>,
}

async fn list_sessions(app: &TestApp) -> Vec<SessionRow> {
    sqlx::query_as(
        "SELECT user_id, token_hash, created_at, last_used_at, expires_at, revoked_at
         FROM sessions ORDER BY created_at, id",
    )
    .fetch_all(&app.db)
    .await
    .unwrap()
}

async fn count_sessions(app: &TestApp) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM sessions")
        .fetch_one(&app.db)
        .await
        .unwrap()
}

async fn get_user_id(app: &TestApp) -> Uuid {
    sqlx::query_scalar("SELECT id FROM users")
        .fetch_one(&app.db)
        .await
        .unwrap()
}

async fn get_throttle(app: &TestApp) -> (i32, Option<DateTime<Utc>>) {
    sqlx::query_as("SELECT failed_count, locked_until FROM login_throttles")
        .fetch_one(&app.db)
        .await
        .unwrap()
}

async fn wait_for_failed_count(app: &TestApp, count: i32) {
    while get_throttle(app).await.0 != count {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

async fn list_throttles(app: &TestApp) -> Vec<(Vec<u8>, i32)> {
    sqlx::query_as("SELECT email_hmac, failed_count FROM login_throttles")
        .fetch_all(&app.db)
        .await
        .unwrap()
}

fn extract_token(response: &TestResponse) -> String {
    let body = response.json();
    let object = body.as_object().expect("the body is a JSON object");
    assert_eq!(object.len(), 1, "the body only holds the token: {body}");
    object["token"]
        .as_str()
        .expect("the token is a string")
        .to_string()
}

fn assert_invalid_credentials(response: &TestResponse) {
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    assert_eq!(response.json(), json!({ "code": "invalid_credentials" }));
}

fn assert_locked(response: &TestResponse) {
    assert_eq!(response.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(response.json(), json!({ "code": "login_locked" }));
}

async fn fail_login(app: &TestApp, email: &str, times: usize) {
    for attempt in 1..=times {
        let response = login(app, email, WRONG_PASSWORD).await;
        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "failed attempt {attempt} of {times} is not locked yet"
        );
    }
}

#[sqlx::test]
async fn user_auth_s20_logs_in_with_a_normalized_email_and_creates_a_session(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let logged_in_at = helpers::get_start_time() + TimeDelta::minutes(10);
    app.clock.set(logged_in_at);

    let response = login(&app, " AN@example.com", PASSWORD).await;

    assert_eq!(response.status, StatusCode::OK);
    let token = extract_token(&response);
    assert_eq!(URL_SAFE_NO_PAD.decode(&token).unwrap().len(), 32);
    let sessions = list_sessions(&app).await;
    assert_eq!(sessions.len(), 1);
    let session = &sessions[0];
    assert_eq!(session.user_id, get_user_id(&app).await);
    assert_eq!(
        session.token_hash,
        Sha256::digest(token.as_bytes()).to_vec()
    );
    assert_eq!(session.created_at, logged_in_at);
    assert_eq!(session.last_used_at, logged_in_at);
    assert_eq!(session.expires_at, logged_in_at + SESSION_LIFETIME);
    assert_eq!(session.revoked_at, None);
}

#[sqlx::test]
async fn user_auth_r8_each_login_creates_its_own_session(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;

    let laptop = extract_token(&login(&app, "an@example.com", PASSWORD).await);
    let phone = extract_token(&login(&app, "an@example.com", PASSWORD).await);

    assert_ne!(laptop, phone);
    assert_eq!(count_sessions(&app).await, 2);
}

#[sqlx::test]
async fn user_auth_s21_a_wrong_password_and_an_unknown_email_get_the_same_error(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;

    let wrong_password = login(&app, "an@example.com", WRONG_PASSWORD).await;
    let unknown_email = login(&app, "nobody@example.com", PASSWORD).await;

    assert_invalid_credentials(&wrong_password);
    assert_invalid_credentials(&unknown_email);
    assert_eq!(wrong_password.body, unknown_email.body);
    assert_eq!(count_sessions(&app).await, 0);
}

#[sqlx::test]
async fn user_auth_s22_the_right_password_on_an_unverified_account_asks_for_verification(
    db: PgPool,
) {
    let app = helpers::build_test_app(db);
    register_account(&app, "an@example.com").await;

    let response = login(&app, "an@example.com", PASSWORD).await;

    assert_eq!(response.status, StatusCode::FORBIDDEN);
    assert_eq!(response.json(), json!({ "code": "email_not_verified" }));
    assert_eq!(count_sessions(&app).await, 0);
}

#[sqlx::test]
async fn user_auth_s22_a_wrong_password_on_an_unverified_account_is_invalid_credentials(
    db: PgPool,
) {
    let app = helpers::build_test_app(db);
    register_account(&app, "an@example.com").await;

    let response = login(&app, "an@example.com", WRONG_PASSWORD).await;

    assert_invalid_credentials(&response);
}

#[sqlx::test]
async fn user_auth_s22_the_right_password_on_an_unverified_account_is_not_a_failure(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_account(&app, "an@example.com").await;
    fail_login(&app, "an@example.com", 4).await;

    let first = login(&app, "an@example.com", PASSWORD).await;
    app.finish_background_tasks().await;
    let second = login(&app, "an@example.com", PASSWORD).await;

    for response in [first, second] {
        assert_eq!(response.status, StatusCode::FORBIDDEN);
        assert_eq!(response.json(), json!({ "code": "email_not_verified" }));
    }
}

#[sqlx::test]
async fn user_auth_s23_the_fifth_failure_in_a_row_locks_the_email(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    fail_login(&app, "an@example.com", 4).await;

    let response = login(&app, "an@example.com", WRONG_PASSWORD).await;

    assert_locked(&response);
}

#[sqlx::test]
async fn user_auth_s24_the_right_password_is_rejected_while_locked(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let locked_at = helpers::get_start_time() + TimeDelta::minutes(1);
    app.clock.set(locked_at);
    fail_login(&app, "an@example.com", 4).await;
    assert_locked(&login(&app, "an@example.com", WRONG_PASSWORD).await);

    let right_away = login(&app, "an@example.com", PASSWORD).await;
    app.clock
        .set(locked_at + LOCK_DURATION - TimeDelta::seconds(1));
    let just_before_unlock = login(&app, " AN@example.com", PASSWORD).await;

    assert_locked(&right_away);
    assert_locked(&just_before_unlock);
    assert_eq!(count_sessions(&app).await, 0);
}

#[sqlx::test]
async fn user_auth_s25_the_lock_ends_after_30_minutes_and_resets_the_counter(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let locked_at = helpers::get_start_time() + TimeDelta::minutes(1);
    app.clock.set(locked_at);
    fail_login(&app, "an@example.com", 4).await;
    assert_locked(&login(&app, "an@example.com", WRONG_PASSWORD).await);
    app.clock
        .set(locked_at + LOCK_DURATION + TimeDelta::seconds(1));

    let response = login(&app, "an@example.com", PASSWORD).await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(count_sessions(&app).await, 1);
    fail_login(&app, "an@example.com", 4).await;
}

#[sqlx::test]
async fn user_auth_r7_failures_after_the_lock_ends_count_from_one(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let locked_at = helpers::get_start_time() + TimeDelta::minutes(1);
    app.clock.set(locked_at);
    fail_login(&app, "an@example.com", 4).await;
    assert_locked(&login(&app, "an@example.com", WRONG_PASSWORD).await);
    app.clock
        .set(locked_at + LOCK_DURATION + TimeDelta::seconds(1));

    fail_login(&app, "an@example.com", 4).await;

    assert_locked(&login(&app, "an@example.com", WRONG_PASSWORD).await);
}

#[sqlx::test]
async fn user_auth_s26_a_successful_login_resets_the_counter(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    fail_login(&app, "an@example.com", 3).await;
    assert_eq!(
        login(&app, "an@example.com", PASSWORD).await.status,
        StatusCode::OK
    );

    fail_login(&app, "an@example.com", 4).await;

    let response = login(&app, "an@example.com", PASSWORD).await;
    assert_eq!(response.status, StatusCode::OK);
}

#[sqlx::test]
async fn user_auth_s27_an_unknown_email_locks_the_same_way(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    fail_login(&app, "an@example.com", 4).await;
    fail_login(&app, "nobody@example.com", 4).await;

    let known = login(&app, "an@example.com", WRONG_PASSWORD).await;
    let unknown = login(&app, "nobody@example.com", WRONG_PASSWORD).await;

    assert_locked(&unknown);
    assert_eq!(unknown.status, known.status);
    assert_eq!(unknown.body, known.body);
}

#[sqlx::test]
async fn user_auth_s47_counts_failures_by_email_hmac_without_storing_the_email(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;

    login(&app, "an@example.com", WRONG_PASSWORD).await;
    login(&app, " AN@Example.com", WRONG_PASSWORD).await;

    let user_email_hmac: Vec<u8> = sqlx::query_scalar("SELECT email_hmac FROM users")
        .fetch_one(&app.db)
        .await
        .unwrap();
    assert_eq!(list_throttles(&app).await, vec![(user_email_hmac, 2)]);
    assert_stored_nowhere(&app, &["an@example.com"]).await;
}

#[sqlx::test]
async fn user_auth_s47_failures_on_an_unknown_email_are_stored_without_the_email(db: PgPool) {
    let app = helpers::build_test_app(db);

    login(&app, "nobody@example.com", WRONG_PASSWORD).await;

    let throttles = list_throttles(&app).await;
    assert_eq!(throttles.len(), 1);
    assert_eq!(throttles[0].1, 1);
    assert_stored_nowhere(&app, &["nobody@example.com"]).await;
}

#[sqlx::test]
async fn user_auth_r7_two_failures_at_the_same_time_both_count(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;

    let (first, second) = tokio::join!(
        login(&app, "an@example.com", WRONG_PASSWORD),
        login(&app, "an@example.com", WRONG_PASSWORD),
    );

    assert_invalid_credentials(&first);
    assert_invalid_credentials(&second);
    let throttles = list_throttles(&app).await;
    assert_eq!(throttles.len(), 1);
    assert_eq!(throttles[0].1, 2);
}

#[sqlx::test]
async fn user_auth_r7_rejects_a_malformed_email_without_counting_it(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = login(&app, "an@", WRONG_PASSWORD).await;

    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response.json(),
        json!({ "code": "validation_failed", "fields": { "email": ["email_invalid"] } })
    );
    assert!(list_throttles(&app).await.is_empty());
}

#[sqlx::test]
async fn user_auth_s59_a_system_error_while_checking_the_password_does_not_count(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    fail_login(&app, "an@example.com", 4).await;
    sqlx::query("UPDATE users SET password_hash = 'not-an-argon2-hash'")
        .execute(&app.db)
        .await
        .unwrap();

    let response = login(&app, "an@example.com", PASSWORD).await;

    assert_eq!(response.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(response.json(), json!({ "code": "internal_error" }));
    assert_eq!(count_sessions(&app).await, 0);
    app.finish_background_tasks().await;
    assert_eq!(get_throttle(&app).await, (4, None));
}

#[sqlx::test]
async fn user_auth_s60_a_login_dropped_during_verification_does_not_count(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    fail_login(&app, "an@example.com", 4).await;
    let busy = app.occupy_every_cpu_slot().await;

    tokio::select! {
        response = login(&app, "an@example.com", PASSWORD) => {
            panic!("the login ended with {} before it was dropped", response.status)
        }
        () = wait_for_failed_count(&app, 5) => {}
    }
    drop(busy);
    app.finish_background_tasks().await;

    assert_eq!(get_throttle(&app).await, (4, None));
    let response = login(&app, "an@example.com", PASSWORD).await;
    assert_eq!(response.status, StatusCode::OK);
}

#[sqlx::test]
async fn user_auth_s64_an_overlong_password_is_refused_without_hashing_or_counting(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let busy = app.occupy_every_cpu_slot().await;

    for password in ["a".repeat(129), "a".repeat(2 * 1024 * 1024 - 1024)] {
        let response = login(&app, "an@example.com", &password).await;

        assert_invalid_credentials(&response);
    }
    drop(busy);
    app.finish_background_tasks().await;
    assert!(list_throttles(&app).await.is_empty());
}
