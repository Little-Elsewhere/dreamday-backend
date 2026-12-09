use axum::http::StatusCode;
use chrono::TimeDelta;
use sqlx::PgPool;

use super::{
    assert_unauthenticated, check_session, get_session_times, logout, register_verified_account,
    start_session,
};
use crate::helpers;

#[sqlx::test]
async fn user_auth_s30_logging_out_on_one_device_keeps_the_other_session(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let laptop = start_session(&app, "an@example.com").await;
    let phone = start_session(&app, "an@example.com").await;

    let response = logout(&app, &phone).await;

    assert_eq!(response.status, StatusCode::NO_CONTENT);
    assert!(response.body.is_empty());
    assert_eq!(
        check_session(&app, &laptop).await.status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(get_session_times(&app, &laptop).await.revoked_at, None);
}

#[sqlx::test]
async fn user_auth_s31_a_token_cannot_be_used_after_logout(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let token = start_session(&app, "an@example.com").await;
    let logged_out_at = helpers::get_start_time() + TimeDelta::minutes(5);
    app.clock.set(logged_out_at);

    logout(&app, &token).await;

    assert_unauthenticated(&check_session(&app, &token).await);
    assert_eq!(
        get_session_times(&app, &token).await.revoked_at,
        Some(logged_out_at)
    );
}

#[sqlx::test]
async fn user_auth_s31_logging_out_twice_with_the_same_token_is_rejected(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let token = start_session(&app, "an@example.com").await;
    let logged_out_at = helpers::get_start_time() + TimeDelta::minutes(5);
    app.clock.set(logged_out_at);
    logout(&app, &token).await;
    app.clock.set(logged_out_at + TimeDelta::minutes(1));

    let again = logout(&app, &token).await;

    assert_unauthenticated(&again);
    assert_eq!(
        get_session_times(&app, &token).await.revoked_at,
        Some(logged_out_at)
    );
}

#[sqlx::test]
async fn user_auth_s42_logging_out_without_a_session_is_rejected(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = app
        .send_with_authorization("POST", "/auth/logout", None)
        .await;

    assert_unauthenticated(&response);
}
