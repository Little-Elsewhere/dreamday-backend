use std::sync::Arc;

use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::task::JoinSet;

use super::assert_stored_nowhere;
use crate::helpers;
use crate::helpers::{APP_URL, TestApp};

const VALID_PASSWORD: &str = "Dalat@2026";

fn build_registration(email: &str, password: &str, display_name: &str) -> Value {
    json!({ "email": email, "password": password, "display_name": display_name })
}

async fn register(
    app: &TestApp,
    email: &str,
    password: &str,
    display_name: &str,
) -> helpers::TestResponse {
    app.post_json(
        "/auth/register",
        "en",
        build_registration(email, password, display_name),
    )
    .await
}

async fn count_users(app: &TestApp) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&app.db)
        .await
        .unwrap()
}

async fn get_password_hash(app: &TestApp) -> String {
    sqlx::query_scalar("SELECT password_hash FROM users")
        .fetch_one(&app.db)
        .await
        .unwrap()
}

async fn count_active_verification_tokens(app: &TestApp) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM email_tokens WHERE purpose = 'verify_email' AND revoked_at IS NULL",
    )
    .fetch_one(&app.db)
    .await
    .unwrap()
}

fn assert_rejected(response: &helpers::TestResponse, field: &str, codes: &[&str]) {
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    let body = response.json();
    assert_eq!(body["code"], "validation_failed");
    assert_eq!(body["fields"][field], json!(codes));
}

#[sqlx::test]
async fn user_auth_s1_registers_with_a_normalized_email_and_sends_verification(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = register(&app, "An@Example.com ", VALID_PASSWORD, "An").await;

    assert_eq!(response.status, StatusCode::ACCEPTED);
    assert!(response.body.is_empty());
    assert_eq!(count_users(&app).await, 1);
    let verified: Option<chrono::DateTime<chrono::Utc>> =
        sqlx::query_scalar("SELECT email_verified_at FROM users")
            .fetch_one(&app.db)
            .await
            .unwrap();
    assert_eq!(verified, None);
    let emails = app.wait_for_emails(1).await;
    assert_eq!(emails[0].to, "an@example.com");
    assert!(
        emails[0]
            .body
            .contains(&format!("{APP_URL}/en/verify-email?token="))
    );
    assert!(emails[0].body.contains("expires in 15 minutes"));
}

#[sqlx::test]
async fn user_auth_s3_registering_a_verified_email_sends_an_account_notice(db: PgPool) {
    let app = helpers::build_test_app(db);
    let first = register(&app, "an@example.com", VALID_PASSWORD, "An").await;
    app.wait_for_emails(1).await;
    sqlx::query("UPDATE users SET email_verified_at = now()")
        .execute(&app.db)
        .await
        .unwrap();
    let hash_before = get_password_hash(&app).await;

    let second = register(&app, "an@example.com", "Other@2026", "Someone").await;

    assert_eq!(second.status, first.status);
    assert_eq!(second.body, first.body);
    assert_eq!(count_users(&app).await, 1);
    assert_eq!(get_password_hash(&app).await, hash_before);
    let emails = app.wait_for_emails(2).await;
    assert_eq!(emails[1].to, "an@example.com");
    assert!(emails[1].body.contains(&format!("{APP_URL}/en/login")));
    assert!(
        emails[1]
            .body
            .contains(&format!("{APP_URL}/en/forgot-password"))
    );
    assert!(!emails[1].body.contains("verify-email"));
}

#[sqlx::test]
async fn user_auth_s4_registering_an_unverified_email_resends_verification(db: PgPool) {
    let app = helpers::build_test_app(db);
    let first = register(&app, "an@example.com", VALID_PASSWORD, "An").await;
    app.wait_for_emails(1).await;
    let hash_before = get_password_hash(&app).await;
    app.clock
        .set(helpers::get_start_time() + TimeDelta::seconds(61));

    let second = register(&app, "an@example.com", "Other@2026", "An").await;

    assert_eq!(second.status, first.status);
    assert_eq!(second.body, first.body);
    assert_eq!(count_users(&app).await, 1);
    assert_eq!(get_password_hash(&app).await, hash_before);
    assert_eq!(count_active_verification_tokens(&app).await, 1);
    let emails = app.wait_for_emails(2).await;
    assert_eq!(emails[1].to, "an@example.com");
    assert!(
        emails[1]
            .body
            .contains(&format!("{APP_URL}/en/verify-email?token="))
    );
}

#[sqlx::test]
async fn user_auth_r2_concurrent_registrations_of_one_email_are_all_accepted(db: PgPool) {
    let app = Arc::new(helpers::build_test_app(db));
    let mut requests = JoinSet::new();
    for _ in 0..5 {
        let app = app.clone();
        requests.spawn(async move { register(&app, "an@example.com", VALID_PASSWORD, "An").await });
    }

    while let Some(response) = requests.join_next().await {
        assert_eq!(response.unwrap().status, StatusCode::ACCEPTED);
    }
    assert_eq!(count_users(&app).await, 1);
    assert_eq!(count_active_verification_tokens(&app).await, 1);
    let emails = app.finish_background_tasks().await;
    assert_eq!(emails.len(), 1);
    assert_eq!(emails[0].to, "an@example.com");
}

#[sqlx::test]
async fn user_auth_s5_rejects_a_password_that_is_too_short(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = register(&app, "an@example.com", "Dl@t123", "An").await;

    assert_rejected(&response, "password", &["password_length"]);
    assert_eq!(count_users(&app).await, 0);
    assert!(app.mailer.sent().is_empty());
}

#[sqlx::test]
async fn user_auth_s6_rejects_a_password_that_is_too_long(db: PgPool) {
    let app = helpers::build_test_app(db);
    let password = format!("Aa1!{}", "a".repeat(125));

    let response = register(&app, "an@example.com", &password, "An").await;

    assert_rejected(&response, "password", &["password_length"]);
}

#[sqlx::test]
async fn user_auth_s7_reports_every_missing_character_class(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = register(&app, "an@example.com", "dalatmuadong", "An").await;

    assert_rejected(
        &response,
        "password",
        &[
            "password_missing_uppercase",
            "password_missing_digit",
            "password_missing_special",
        ],
    );
}

#[sqlx::test]
async fn user_auth_s8_rejects_a_password_without_lowercase(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = register(&app, "an@example.com", "DALAT@2026", "An").await;

    assert_rejected(&response, "password", &["password_missing_lowercase"]);
}

#[sqlx::test]
async fn user_auth_s9_does_not_count_spaces_as_special_characters(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = register(&app, "an@example.com", "Da lat 2026", "An").await;

    assert_rejected(&response, "password", &["password_missing_special"]);
}

#[sqlx::test]
async fn user_auth_s10_accepts_a_vietnamese_password(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = register(&app, "an@example.com", "Đà Lạt mùa đông 2026!", "An").await;

    assert_eq!(response.status, StatusCode::ACCEPTED);
    assert_eq!(count_users(&app).await, 1);
}

#[sqlx::test]
async fn user_auth_s11_rejects_a_display_name_of_only_spaces(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = register(&app, "an@example.com", VALID_PASSWORD, "   ").await;

    assert_rejected(&response, "display_name", &["display_name_length"]);
}

#[sqlx::test]
async fn user_auth_s12_rejects_a_malformed_email(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = register(&app, "an@", VALID_PASSWORD, "An").await;

    assert_rejected(&response, "email", &["email_invalid"]);
}

#[sqlx::test]
async fn user_auth_s48_rejects_a_body_it_cannot_read(db: PgPool) {
    let app = helpers::build_test_app(db);
    let json = Some("application/json");
    let unreadable_bodies = [
        (json, r#"{"email": "an@example.com""#),
        (
            json,
            r#"{"email": "an@example.com", "password": "Dalat@2026"}"#,
        ),
        (
            json,
            r#"{"email": "an@example.com", "password": "Dalat@2026", "display_name": 42}"#,
        ),
        (
            None,
            r#"{"email": "an@example.com", "password": "Dalat@2026", "display_name": "An"}"#,
        ),
        (
            Some("text/plain"),
            r#"{"email": "an@example.com", "password": "Dalat@2026", "display_name": "An"}"#,
        ),
    ];

    for (content_type, body) in unreadable_bodies {
        let response = app.post_raw("/auth/register", content_type, body).await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(response.json(), json!({ "code": "invalid_body" }), "{body}");
    }
    assert_eq!(count_users(&app).await, 0);
    assert!(app.mailer.sent().is_empty());
}

#[sqlx::test]
async fn user_auth_s49_rejects_a_body_larger_than_2_mb(db: PgPool) {
    let app = helpers::build_test_app(db);
    let display_name = "A".repeat(2 * 1024 * 1024);
    let body = json!({ "email": "an@example.com", "password": VALID_PASSWORD, "display_name": display_name });

    let response = app
        .post_raw(
            "/auth/register",
            Some("application/json"),
            &body.to_string(),
        )
        .await;

    assert_eq!(response.status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(response.json(), json!({ "code": "payload_too_large" }));
    assert_eq!(count_users(&app).await, 0);
    assert!(app.mailer.sent().is_empty());
}

#[sqlx::test]
async fn user_auth_s45_sends_the_verification_email_in_vietnamese(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = app
        .post_json(
            "/auth/register",
            "vi",
            build_registration("an@example.com", VALID_PASSWORD, "An"),
        )
        .await;

    assert_eq!(response.status, StatusCode::ACCEPTED);
    let emails = app.wait_for_emails(1).await;
    assert_eq!(emails[0].subject, "Xác thực email Dreamday");
    assert!(
        emails[0]
            .body
            .contains(&format!("{APP_URL}/vi/verify-email?token="))
    );
    assert!(emails[0].body.contains("hiệu lực trong 15 phút"));
}

#[sqlx::test]
async fn user_auth_s46_stores_no_plaintext_email_or_display_name(db: PgPool) {
    let app = helpers::build_test_app(db);
    register(&app, "an@example.com", VALID_PASSWORD, "Nguyễn Văn An").await;
    let emails = app.wait_for_emails(1).await;

    assert_stored_nowhere(&app, &["an@example.com", "Nguyễn Văn An"]).await;
    assert_eq!(emails[0].to, "an@example.com");

    let again = register(&app, "AN@example.com", VALID_PASSWORD, "An").await;

    assert_eq!(again.status, StatusCode::ACCEPTED);
    assert_eq!(count_users(&app).await, 1);
}

async fn register_verified_and_get_account_notice(app: &TestApp) -> helpers::TestResponse {
    let first = register(app, "an@example.com", VALID_PASSWORD, "An").await;
    app.wait_for_emails(1).await;
    sqlx::query("UPDATE users SET email_verified_at = now()")
        .execute(&app.db)
        .await
        .unwrap();
    register(app, "an@example.com", VALID_PASSWORD, "An").await;
    app.wait_for_emails(2).await;
    first
}

#[sqlx::test]
async fn user_auth_s62_a_repeat_registration_within_60_seconds_sends_no_notice(db: PgPool) {
    let app = helpers::build_test_app(db);
    let first = register_verified_and_get_account_notice(&app).await;
    app.clock
        .set(helpers::get_start_time() + TimeDelta::seconds(30));

    let response = register(&app, "an@example.com", VALID_PASSWORD, "An").await;

    assert_eq!(response.status, first.status);
    assert_eq!(response.body, first.body);
    assert_eq!(app.finish_background_tasks().await.len(), 2);
}

#[sqlx::test]
async fn user_auth_s63_a_repeat_registration_after_60_seconds_sends_the_notice_again(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_and_get_account_notice(&app).await;
    app.clock
        .set(helpers::get_start_time() + TimeDelta::seconds(61));

    register(&app, "an@example.com", VALID_PASSWORD, "An").await;

    let emails = app.finish_background_tasks().await;
    assert_eq!(emails.len(), 3);
    assert_eq!(emails[2].to, "an@example.com");
    assert!(emails[2].body.contains(&format!("{APP_URL}/en/login")));
    assert!(!emails[2].body.contains("verify-email"));
}

#[sqlx::test]
async fn user_auth_s65_rejects_an_email_with_an_ip_domain(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = register(&app, "an@[10.0.0.1]", VALID_PASSWORD, "An").await;

    assert_rejected(&response, "email", &["email_invalid"]);
    assert_eq!(count_users(&app).await, 0);
    assert!(app.finish_background_tasks().await.is_empty());
}

#[sqlx::test]
async fn user_auth_s43_the_verification_link_keeps_the_return_path(db: PgPool) {
    let app = helpers::build_test_app(db);

    app.post_json(
        "/auth/register",
        "en",
        json!({
            "email": "an@example.com",
            "password": VALID_PASSWORD,
            "display_name": "An",
            "next": "/trips/abc/invitations/xyz?from=email"
        }),
    )
    .await;

    let emails = app.wait_for_emails(1).await;
    assert!(
        emails[0]
            .body
            .contains("&next=%2Ftrips%2Fabc%2Finvitations%2Fxyz%3Ffrom%3Demail"),
        "{}",
        emails[0].body
    );
}

#[sqlx::test]
async fn user_auth_s44_a_return_path_outside_the_app_is_dropped(db: PgPool) {
    let app = helpers::build_test_app(db);

    for (index, next) in ["https://evil.example", "//evil.example", "/\\evil.example"]
        .into_iter()
        .enumerate()
    {
        app.post_json(
            "/auth/register",
            "en",
            json!({
                "email": format!("an{index}@example.com"),
                "password": VALID_PASSWORD,
                "display_name": "An",
                "next": next
            }),
        )
        .await;
    }

    let emails = app.wait_for_emails(3).await;
    for email in emails {
        assert!(!email.body.contains("next="), "{}", email.body);
    }
}
