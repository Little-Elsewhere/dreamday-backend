use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::json;
use sqlx::PgPool;

use super::{
    VERIFY_LINK_MARKER, extract_link_token, register_account, resend_verification, verify_email,
};
use crate::helpers;
use crate::helpers::{APP_URL, TestApp, TestResponse};

async fn count_verification_tokens(app: &TestApp) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM email_tokens WHERE purpose = 'verify_email'")
        .fetch_one(&app.db)
        .await
        .unwrap()
}

fn assert_generic_acceptance(response: &TestResponse) {
    assert_eq!(response.status, StatusCode::ACCEPTED);
    assert!(response.body.is_empty());
}

#[sqlx::test]
async fn user_auth_s17_resending_to_an_unverified_account_sends_a_new_link(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_account(&app, "an@example.com").await;
    app.wait_for_emails(1).await;
    app.clock
        .set(helpers::get_start_time() + TimeDelta::seconds(61));

    let response = resend_verification(&app, " AN@example.com").await;

    assert_generic_acceptance(&response);
    let emails = app.wait_for_emails(2).await;
    assert_eq!(emails[1].to, "an@example.com");
    assert!(
        emails[1]
            .body
            .contains(&format!("{APP_URL}/en/verify-email?token="))
    );
    assert_ne!(
        extract_link_token(&emails[1], VERIFY_LINK_MARKER),
        extract_link_token(&emails[0], VERIFY_LINK_MARKER)
    );
    assert_eq!(count_verification_tokens(&app).await, 2);
}

#[sqlx::test]
async fn user_auth_s18_resending_within_60_seconds_sends_nothing(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_account(&app, "an@example.com").await;
    let first = app.wait_for_emails(1).await;
    app.clock
        .set(helpers::get_start_time() + TimeDelta::seconds(20));

    let response = resend_verification(&app, "an@example.com").await;

    assert_generic_acceptance(&response);
    assert_eq!(app.finish_background_tasks().await.len(), 1);
    assert_eq!(count_verification_tokens(&app).await, 1);
    let still_valid = verify_email(&app, &extract_link_token(&first[0], VERIFY_LINK_MARKER)).await;
    assert_eq!(still_valid.status, StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn user_auth_s18_a_resend_after_the_cooldown_is_sent_again(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_account(&app, "an@example.com").await;
    app.wait_for_emails(1).await;
    app.clock
        .set(helpers::get_start_time() + TimeDelta::seconds(20));
    resend_verification(&app, "an@example.com").await;
    app.clock
        .set(helpers::get_start_time() + TimeDelta::seconds(61));

    let response = resend_verification(&app, "an@example.com").await;

    assert_generic_acceptance(&response);
    assert_eq!(app.wait_for_emails(2).await.len(), 2);
}

#[sqlx::test]
async fn user_auth_s19_resending_to_an_unknown_email_sends_nothing(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = resend_verification(&app, "nobody@example.com").await;

    assert_generic_acceptance(&response);
    assert!(app.finish_background_tasks().await.is_empty());
    assert_eq!(count_verification_tokens(&app).await, 0);
}

#[sqlx::test]
async fn user_auth_s19_resending_to_a_verified_account_sends_nothing(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_account(&app, "an@example.com").await;
    app.wait_for_emails(1).await;
    sqlx::query("UPDATE users SET email_verified_at = now()")
        .execute(&app.db)
        .await
        .unwrap();
    app.clock
        .set(helpers::get_start_time() + TimeDelta::seconds(61));

    let response = resend_verification(&app, "an@example.com").await;

    assert_generic_acceptance(&response);
    assert_eq!(app.finish_background_tasks().await.len(), 1);
    assert_eq!(count_verification_tokens(&app).await, 1);
}

#[sqlx::test]
async fn user_auth_r5_rejects_a_malformed_email(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = resend_verification(&app, "an@").await;

    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response.json(),
        json!({ "code": "validation_failed", "fields": { "email": ["email_invalid"] } })
    );
}
