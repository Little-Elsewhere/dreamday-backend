use std::time::Duration;

use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

use super::{
    RESET_LINK_MARKER, check_session, extract_link_token, forgot_password, login, register_account,
    register_verified_account, reset_password, start_session,
};
use crate::helpers;
use crate::helpers::{TestApp, TestResponse};

const PASSWORD: &str = "Dalat@2026";
const NEW_PASSWORD: &str = "Moi@2026dalat";

fn assert_server_busy(response: &TestResponse) {
    assert_eq!(response.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(response.json(), json!({ "code": "server_busy" }));
}

async fn count_rows(app: &TestApp, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
        .fetch_one(&app.db)
        .await
        .unwrap()
}

async fn list_failed_counts(app: &TestApp) -> Vec<i32> {
    sqlx::query_scalar("SELECT failed_count FROM login_throttles")
        .fetch_all(&app.db)
        .await
        .unwrap()
}

#[sqlx::test]
async fn user_auth_s50_a_login_is_refused_while_hashing_is_busy_and_does_not_count(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let busy = app.occupy_every_cpu_slot().await;

    let response = login(&app, "an@example.com", PASSWORD).await;

    assert_server_busy(&response);
    assert_eq!(count_rows(&app, "sessions").await, 0);
    assert!(
        list_failed_counts(&app)
            .await
            .iter()
            .all(|count| *count == 0)
    );
    drop(busy);
}

#[sqlx::test]
async fn user_auth_s51_a_registration_is_refused_while_hashing_is_busy(db: PgPool) {
    let app = helpers::build_test_app(db);
    let busy = app.occupy_every_cpu_slot().await;

    let response = register_account(&app, "an@example.com").await;

    assert_server_busy(&response);
    assert_eq!(count_rows(&app, "users").await, 0);
    assert!(app.finish_background_tasks().await.is_empty());
    drop(busy);
}

#[sqlx::test]
async fn user_auth_s52_a_reset_is_refused_while_hashing_is_busy_and_keeps_the_link(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    forgot_password(&app, "an@example.com").await;
    let emails = app.wait_for_emails(2).await;
    let token = extract_link_token(&emails[1], RESET_LINK_MARKER);
    let busy = app.occupy_every_cpu_slot().await;

    let response = reset_password(&app, &token, NEW_PASSWORD).await;

    assert_server_busy(&response);
    drop(busy);
    assert_eq!(
        login(&app, "an@example.com", PASSWORD).await.status,
        StatusCode::OK
    );
    let retry = reset_password(&app, &token, NEW_PASSWORD).await;
    assert_eq!(retry.status, StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn user_auth_s53_a_session_check_is_served_while_hashing_is_busy(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let token = start_session(&app, "an@example.com").await;
    let busy = app.occupy_every_cpu_slot().await;

    let response = check_session(&app, &token).await;

    assert_eq!(response.status, StatusCode::NO_CONTENT);
    drop(busy);
}

#[sqlx::test]
async fn user_auth_s54_a_login_waits_for_a_slot_freed_in_time(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let busy = app.occupy_every_cpu_slot().await;

    let (response, ()) = tokio::join!(login(&app, "an@example.com", PASSWORD), async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        drop(busy);
    });

    assert_eq!(response.status, StatusCode::OK);
}
