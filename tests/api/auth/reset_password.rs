use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::json;
use sqlx::PgPool;

use super::{
    RESET_LINK_MARKER, VERIFY_LINK_MARKER, assert_unauthenticated, check_session,
    extract_link_token, forgot_password, get_email_verified_at, login, register_account,
    register_verified_account, reset_password, start_session,
};
use crate::helpers;
use crate::helpers::{TestApp, TestResponse};

const OLD_PASSWORD: &str = "Dalat@2026";
const NEW_PASSWORD: &str = "Moi@2026dalat";

async fn request_reset_token(app: &TestApp, email: &str) -> String {
    let before = app.mailer.sent().len();
    forgot_password(app, email).await;
    let emails = app.wait_for_emails(before + 1).await;
    extract_link_token(&emails[before], RESET_LINK_MARKER)
}

fn assert_token_rejected(response: &TestResponse, code: &str) {
    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    assert_eq!(response.json(), json!({ "code": code }));
}

async fn assert_can_log_in_with(app: &TestApp, password: &str) {
    let response = login(app, "an@example.com", password).await;
    assert_eq!(
        response.status,
        StatusCode::OK,
        "logging in with {password}"
    );
}

#[sqlx::test]
async fn user_auth_s35_a_reset_changes_the_password_and_revokes_every_session(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let laptop = start_session(&app, "an@example.com").await;
    let phone = start_session(&app, "an@example.com").await;
    let token = request_reset_token(&app, "an@example.com").await;

    let response = reset_password(&app, &token, NEW_PASSWORD).await;

    assert_eq!(response.status, StatusCode::NO_CONTENT);
    assert!(response.body.is_empty());
    assert_unauthenticated(&check_session(&app, &laptop).await);
    assert_unauthenticated(&check_session(&app, &phone).await);
    let old_password = login(&app, "an@example.com", OLD_PASSWORD).await;
    assert_eq!(old_password.status, StatusCode::UNAUTHORIZED);
    assert_can_log_in_with(&app, NEW_PASSWORD).await;
}

#[sqlx::test]
async fn user_auth_s36_a_reset_lifts_the_login_lock(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    for _ in 0..5 {
        login(&app, "an@example.com", "Wrong@2026").await;
    }
    let locked = login(&app, "an@example.com", OLD_PASSWORD).await;
    assert_eq!(locked.status, StatusCode::TOO_MANY_REQUESTS);
    let token = request_reset_token(&app, "an@example.com").await;

    reset_password(&app, &token, NEW_PASSWORD).await;

    assert_can_log_in_with(&app, NEW_PASSWORD).await;
}

#[sqlx::test]
async fn user_auth_s37_a_reset_verifies_the_email(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_account(&app, "an@example.com").await;
    app.wait_for_emails(1).await;
    let token = request_reset_token(&app, "an@example.com").await;
    let reset_at = helpers::get_start_time() + TimeDelta::minutes(5);
    app.clock.set(reset_at);

    let response = reset_password(&app, &token, NEW_PASSWORD).await;

    assert_eq!(response.status, StatusCode::NO_CONTENT);
    assert_eq!(get_email_verified_at(&app).await, Some(reset_at));
    assert_can_log_in_with(&app, NEW_PASSWORD).await;
}

#[sqlx::test]
async fn user_auth_r11_a_reset_keeps_an_earlier_verification_time(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let verified_at = get_email_verified_at(&app).await;
    let token = request_reset_token(&app, "an@example.com").await;
    app.clock
        .set(helpers::get_start_time() + TimeDelta::minutes(5));

    reset_password(&app, &token, NEW_PASSWORD).await;

    assert_eq!(get_email_verified_at(&app).await, verified_at);
}

#[sqlx::test]
async fn user_auth_s38_an_expired_link_is_rejected(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let token = request_reset_token(&app, "an@example.com").await;
    app.clock
        .set(helpers::get_start_time() + TimeDelta::minutes(15) + TimeDelta::seconds(1));

    let response = reset_password(&app, &token, NEW_PASSWORD).await;

    assert_token_rejected(&response, "token_expired");
    assert_can_log_in_with(&app, OLD_PASSWORD).await;
}

#[sqlx::test]
async fn user_auth_s38_a_used_link_is_rejected(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let token = request_reset_token(&app, "an@example.com").await;
    reset_password(&app, &token, NEW_PASSWORD).await;

    let response = reset_password(&app, &token, "Lan@2026thu2").await;

    assert_token_rejected(&response, "token_invalid");
    assert_can_log_in_with(&app, NEW_PASSWORD).await;
}

#[sqlx::test]
async fn user_auth_r11_an_unknown_token_is_rejected(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;

    let response = reset_password(&app, "not-a-real-token", NEW_PASSWORD).await;

    assert_token_rejected(&response, "token_invalid");
    assert_can_log_in_with(&app, OLD_PASSWORD).await;
}

#[sqlx::test]
async fn user_auth_r11_a_verification_link_cannot_reset_the_password(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_account(&app, "an@example.com").await;
    let emails = app.wait_for_emails(1).await;
    let verification_token = extract_link_token(&emails[0], VERIFY_LINK_MARKER);

    let response = reset_password(&app, &verification_token, NEW_PASSWORD).await;

    assert_token_rejected(&response, "token_invalid");
    assert_eq!(get_email_verified_at(&app).await, None);
}

#[sqlx::test]
async fn user_auth_r11_an_invalid_new_password_is_rejected_and_keeps_the_link(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let token = request_reset_token(&app, "an@example.com").await;

    let response = reset_password(&app, &token, "dalatmuadong").await;

    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response.json(),
        json!({
            "code": "validation_failed",
            "fields": {
                "password": [
                    "password_missing_uppercase",
                    "password_missing_digit",
                    "password_missing_special",
                ],
            },
        })
    );
    let retry = reset_password(&app, &token, NEW_PASSWORD).await;
    assert_eq!(retry.status, StatusCode::NO_CONTENT);
}
