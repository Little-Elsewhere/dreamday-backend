use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::json;
use sqlx::PgPool;

use super::{
    RESET_LINK_MARKER, extract_link_token, forgot_password, register_verified_account,
    reset_password,
};
use crate::helpers;
use crate::helpers::{APP_URL, TestApp, TestResponse};

const NEW_PASSWORD: &str = "Moi@2026dalat";

async fn count_reset_tokens(app: &TestApp) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM email_tokens WHERE purpose = 'reset_password'")
        .fetch_one(&app.db)
        .await
        .unwrap()
}

fn assert_generic_acceptance(response: &TestResponse) {
    assert_eq!(response.status, StatusCode::ACCEPTED);
    assert!(response.body.is_empty());
}

#[sqlx::test]
async fn user_auth_s32_a_reset_request_for_an_existing_account_sends_a_link(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;

    let response = forgot_password(&app, " AN@example.com").await;

    assert_generic_acceptance(&response);
    let emails = app.wait_for_emails(2).await;
    assert_eq!(emails[1].to, "an@example.com");
    assert!(
        emails[1]
            .body
            .contains(&format!("{APP_URL}/en/reset-password?token="))
    );
    assert!(emails[1].body.contains("expires in 15 minutes"));
    assert_eq!(count_reset_tokens(&app).await, 1);
}

#[sqlx::test]
async fn user_auth_s33_a_reset_request_for_an_unknown_email_sends_nothing(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let known = forgot_password(&app, "an@example.com").await;

    let unknown = forgot_password(&app, "nobody@example.com").await;

    assert_generic_acceptance(&unknown);
    assert_eq!(unknown.body, known.body);
    assert_eq!(app.finish_background_tasks().await.len(), 2);
    assert_eq!(count_reset_tokens(&app).await, 1);
}

#[sqlx::test]
async fn user_auth_s34_a_reset_request_within_60_seconds_sends_nothing(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    forgot_password(&app, "an@example.com").await;
    let first = app.wait_for_emails(2).await;
    app.clock
        .set(helpers::get_start_time() + TimeDelta::seconds(20));

    let response = forgot_password(&app, "an@example.com").await;

    assert_generic_acceptance(&response);
    assert_eq!(app.finish_background_tasks().await.len(), 2);
    assert_eq!(count_reset_tokens(&app).await, 1);
    let token = extract_link_token(&first[1], RESET_LINK_MARKER);
    let still_valid = reset_password(&app, &token, NEW_PASSWORD).await;
    assert_eq!(still_valid.status, StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn user_auth_r10_a_new_link_replaces_the_older_one(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    forgot_password(&app, "an@example.com").await;
    app.wait_for_emails(2).await;
    app.clock
        .set(helpers::get_start_time() + TimeDelta::seconds(61));
    forgot_password(&app, "an@example.com").await;
    let emails = app.wait_for_emails(3).await;
    let old_token = extract_link_token(&emails[1], RESET_LINK_MARKER);
    let new_token = extract_link_token(&emails[2], RESET_LINK_MARKER);

    let old_response = reset_password(&app, &old_token, NEW_PASSWORD).await;
    let new_response = reset_password(&app, &new_token, NEW_PASSWORD).await;

    assert_eq!(old_response.status, StatusCode::BAD_REQUEST);
    assert_eq!(old_response.json(), json!({ "code": "token_invalid" }));
    assert_eq!(new_response.status, StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn user_auth_r15_the_reset_email_uses_the_requested_language(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;

    app.post_json(
        "/auth/forgot-password",
        "vi",
        json!({ "email": "an@example.com" }),
    )
    .await;

    let emails = app.wait_for_emails(2).await;
    assert!(
        emails[1]
            .body
            .contains(&format!("{APP_URL}/vi/reset-password?token="))
    );
    assert!(emails[1].body.contains("hiệu lực trong 15 phút"));
}

#[sqlx::test]
async fn user_auth_r10_rejects_a_malformed_email(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = forgot_password(&app, "an@").await;

    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response.json(),
        json!({ "code": "validation_failed", "fields": { "email": ["email_invalid"] } })
    );
}
