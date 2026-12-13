use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

use super::{
    assert_unauthenticated, check_session, login, register_verified_account, start_session,
};
use crate::helpers;
use crate::helpers::{TestApp, TestResponse};

const PASSWORD: &str = "Dalat@2026";
const NEW_PASSWORD: &str = "Moi@2026dalat";

async fn change_password(
    app: &TestApp,
    token: &str,
    current_password: &str,
    new_password: &str,
) -> TestResponse {
    app.post_json_with_authorization(
        "/auth/change-password",
        &format!("Bearer {token}"),
        json!({ "current_password": current_password, "new_password": new_password }),
    )
    .await
}

#[sqlx::test]
async fn user_auth_s39_changing_the_password_keeps_this_session_and_revokes_the_others(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let laptop = start_session(&app, "an@example.com").await;
    let phone = start_session(&app, "an@example.com").await;

    let response = change_password(&app, &laptop, PASSWORD, NEW_PASSWORD).await;

    assert_eq!(response.status, StatusCode::NO_CONTENT);
    assert_eq!(
        check_session(&app, &laptop).await.status,
        StatusCode::NO_CONTENT
    );
    assert_unauthenticated(&check_session(&app, &phone).await);
    assert_eq!(
        login(&app, "an@example.com", NEW_PASSWORD).await.status,
        StatusCode::OK
    );
    assert_eq!(
        login(&app, "an@example.com", PASSWORD).await.status,
        StatusCode::UNAUTHORIZED
    );
}

#[sqlx::test]
async fn user_auth_s40_a_wrong_current_password_is_reported_on_its_field(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let laptop = start_session(&app, "an@example.com").await;
    let phone = start_session(&app, "an@example.com").await;

    let response = change_password(&app, &laptop, "Wrong@2026", NEW_PASSWORD).await;

    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response.json(),
        json!({ "code": "validation_failed", "fields": { "current_password": ["password_incorrect"] } })
    );
    assert_eq!(
        check_session(&app, &phone).await.status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        login(&app, "an@example.com", PASSWORD).await.status,
        StatusCode::OK
    );
}

#[sqlx::test]
async fn user_auth_r12_the_new_password_follows_the_password_rules(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let token = start_session(&app, "an@example.com").await;

    let response = change_password(&app, &token, PASSWORD, "short").await;

    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response.json()["fields"]["new_password"][0],
        "password_length"
    );
    assert_eq!(
        login(&app, "an@example.com", PASSWORD).await.status,
        StatusCode::OK
    );
}

#[sqlx::test]
async fn user_auth_r12_changing_the_password_needs_a_session(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;

    let response = change_password(&app, "not-a-session", PASSWORD, NEW_PASSWORD).await;

    assert_unauthenticated(&response);
    assert_eq!(
        login(&app, "an@example.com", PASSWORD).await.status,
        StatusCode::OK
    );
}
