use std::time::Duration;

use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::json;
use sqlx::PgPool;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

use super::{
    RESET_LINK_MARKER, VERIFY_LINK_MARKER, forgot_password, register_account,
    register_verified_account, resend_verification,
};
use crate::helpers;
use crate::helpers::{TestApp, TestResponse};

const RESPONSE_DEADLINE: Duration = Duration::from_secs(1);

async fn build_single_connection_app(
    pool_options: PgPoolOptions,
    connect_options: PgConnectOptions,
) -> TestApp {
    let db = pool_options
        .max_connections(1)
        .connect_with(connect_options)
        .await
        .unwrap();
    helpers::build_test_app(db)
}

async fn answer_within_deadline(request: impl Future<Output = TestResponse>) -> TestResponse {
    tokio::time::timeout(RESPONSE_DEADLINE, request)
        .await
        .expect("the request is answered without waiting for the database")
}

fn assert_generic_acceptance(response: &TestResponse) {
    assert_eq!(response.status, StatusCode::ACCEPTED);
    assert!(response.body.is_empty());
}

#[sqlx::test]
async fn user_auth_s55_a_reset_request_is_answered_before_the_account_lookup(
    pool_options: PgPoolOptions,
    connect_options: PgConnectOptions,
) {
    let app = build_single_connection_app(pool_options, connect_options).await;
    register_verified_account(&app, "an@example.com").await;
    let connection = app.db.acquire().await.unwrap();

    let response = answer_within_deadline(forgot_password(&app, "an@example.com")).await;

    assert_generic_acceptance(&response);
    drop(connection);
    let emails = app.finish_background_tasks().await;
    assert_eq!(emails.len(), 2);
    assert_eq!(emails[1].to, "an@example.com");
    assert!(emails[1].body.contains(RESET_LINK_MARKER));
}

#[sqlx::test]
async fn user_auth_s56_a_resend_request_is_answered_before_the_account_lookup(
    pool_options: PgPoolOptions,
    connect_options: PgConnectOptions,
) {
    let app = build_single_connection_app(pool_options, connect_options).await;
    register_account(&app, "an@example.com").await;
    app.wait_for_emails(1).await;
    app.clock
        .set(helpers::get_start_time() + TimeDelta::seconds(61));
    let connection = app.db.acquire().await.unwrap();

    let response = answer_within_deadline(resend_verification(&app, "an@example.com")).await;

    assert_generic_acceptance(&response);
    drop(connection);
    let emails = app.finish_background_tasks().await;
    assert_eq!(emails.len(), 2);
    assert_eq!(emails[1].to, "an@example.com");
    assert!(emails[1].body.contains(VERIFY_LINK_MARKER));
}

#[sqlx::test]
async fn user_auth_s57_a_malformed_email_is_rejected_without_background_work(db: PgPool) {
    let app = helpers::build_test_app(db);

    let responses = [
        forgot_password(&app, "an@").await,
        resend_verification(&app, "an@").await,
    ];

    for response in responses {
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            response.json(),
            json!({ "code": "validation_failed", "fields": { "email": ["email_invalid"] } })
        );
    }
    assert_eq!(app.count_background_tasks(), 0);
}

#[sqlx::test]
async fn user_auth_s66_an_email_with_a_quoted_name_is_rejected(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = forgot_password(&app, "\"an nguyen\"@example.com").await;

    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response.json(),
        json!({ "code": "validation_failed", "fields": { "email": ["email_invalid"] } })
    );
    assert_eq!(app.count_background_tasks(), 0);
}
