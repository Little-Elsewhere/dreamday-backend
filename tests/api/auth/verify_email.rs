use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::json;
use sqlx::PgPool;

use super::{
    VERIFY_LINK_MARKER, extract_link_token, get_email_verified_at, register_account,
    resend_verification, verify_email,
};
use crate::helpers;
use crate::helpers::{TestApp, TestResponse};

async fn register_and_get_token(app: &TestApp) -> String {
    register_account(app, "an@example.com").await;
    let emails = app.wait_for_emails(1).await;
    extract_link_token(&emails[0], VERIFY_LINK_MARKER)
}

fn assert_token_rejected(response: &TestResponse, code: &str) {
    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    assert_eq!(response.json(), json!({ "code": code }));
}

#[sqlx::test]
async fn user_auth_s13_a_valid_link_verifies_the_email(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = register_and_get_token(&app).await;
    let opened_at = helpers::get_start_time() + TimeDelta::minutes(5);
    app.clock.set(opened_at);

    let response = verify_email(&app, &token).await;

    assert_eq!(response.status, StatusCode::NO_CONTENT);
    assert!(response.body.is_empty());
    assert_eq!(get_email_verified_at(&app).await, Some(opened_at));
}

#[sqlx::test]
async fn user_auth_s14_a_used_link_is_rejected_without_changing_the_account(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = register_and_get_token(&app).await;
    verify_email(&app, &token).await;
    let verified_at = get_email_verified_at(&app).await;
    app.clock
        .set(helpers::get_start_time() + TimeDelta::minutes(1));

    let response = verify_email(&app, &token).await;

    assert_token_rejected(&response, "token_invalid");
    assert_eq!(get_email_verified_at(&app).await, verified_at);
}

#[sqlx::test]
async fn user_auth_s15_an_expired_link_is_rejected_as_expired(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = register_and_get_token(&app).await;
    app.clock
        .set(helpers::get_start_time() + TimeDelta::minutes(15) + TimeDelta::seconds(1));

    let response = verify_email(&app, &token).await;

    assert_token_rejected(&response, "token_expired");
    assert_eq!(get_email_verified_at(&app).await, None);
}

#[sqlx::test]
async fn user_auth_s16_an_older_link_stops_working_after_a_resend(db: PgPool) {
    let app = helpers::build_test_app(db);
    let old_token = register_and_get_token(&app).await;
    app.clock
        .set(helpers::get_start_time() + TimeDelta::seconds(61));
    resend_verification(&app, "an@example.com").await;
    let emails = app.wait_for_emails(2).await;
    let new_token = extract_link_token(&emails[1], VERIFY_LINK_MARKER);

    let old_response = verify_email(&app, &old_token).await;
    assert_token_rejected(&old_response, "token_invalid");
    assert_eq!(get_email_verified_at(&app).await, None);

    let new_response = verify_email(&app, &new_token).await;
    assert_eq!(new_response.status, StatusCode::NO_CONTENT);
    assert!(get_email_verified_at(&app).await.is_some());
}

#[sqlx::test]
async fn user_auth_r4_an_unknown_token_is_rejected_as_invalid(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_and_get_token(&app).await;

    let response = verify_email(&app, "not-a-real-token").await;

    assert_token_rejected(&response, "token_invalid");
    assert_eq!(get_email_verified_at(&app).await, None);
}

#[sqlx::test]
async fn user_auth_r4_a_used_link_stays_invalid_after_it_expires(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = register_and_get_token(&app).await;
    verify_email(&app, &token).await;
    app.clock
        .set(helpers::get_start_time() + TimeDelta::minutes(16));

    let response = verify_email(&app, &token).await;

    assert_token_rejected(&response, "token_invalid");
}
