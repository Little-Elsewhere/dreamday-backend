use axum::http::StatusCode;
use chrono::TimeDelta;
use sqlx::PgPool;

use super::{
    SessionTimes, assert_unauthenticated, check_session, get_session_times,
    register_verified_account, start_session,
};
use crate::helpers;
use crate::helpers::TestApp;

const SESSION_LIFETIME: TimeDelta = TimeDelta::days(30);

async fn start_session_at_start_time(app: &TestApp) -> String {
    register_verified_account(app, "an@example.com").await;
    start_session(app, "an@example.com").await
}

#[sqlx::test]
async fn user_auth_s28_a_request_renews_a_session_used_29_days_ago(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = start_session_at_start_time(&app).await;
    let used_at = helpers::get_start_time() + TimeDelta::days(29);
    app.clock.set(used_at);

    let response = check_session(&app, &token).await;

    assert_eq!(response.status, StatusCode::NO_CONTENT);
    assert!(response.body.is_empty());
    assert_eq!(
        get_session_times(&app, &token).await,
        SessionTimes {
            last_used_at: used_at,
            expires_at: used_at + SESSION_LIFETIME,
            revoked_at: None,
        }
    );
}

#[sqlx::test]
async fn user_auth_s28_a_renewed_session_lasts_30_days_from_its_last_use(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = start_session_at_start_time(&app).await;
    let used_at = helpers::get_start_time() + TimeDelta::days(29);
    app.clock.set(used_at);
    check_session(&app, &token).await;

    app.clock
        .set(used_at + SESSION_LIFETIME - TimeDelta::seconds(1));
    let still_valid = check_session(&app, &token).await;

    assert_eq!(still_valid.status, StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn user_auth_s29_a_session_unused_for_31_days_is_rejected(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = start_session_at_start_time(&app).await;
    let before = get_session_times(&app, &token).await;
    app.clock
        .set(helpers::get_start_time() + TimeDelta::days(31));

    let response = check_session(&app, &token).await;

    assert_unauthenticated(&response);
    assert_eq!(get_session_times(&app, &token).await, before);
}

#[sqlx::test]
async fn user_auth_r8_a_session_expires_exactly_30_days_after_its_last_use(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = start_session_at_start_time(&app).await;
    app.clock.set(helpers::get_start_time() + SESSION_LIFETIME);

    let response = check_session(&app, &token).await;

    assert_unauthenticated(&response);
}

#[sqlx::test]
async fn user_auth_s42_a_request_without_a_session_is_rejected(db: PgPool) {
    let app = helpers::build_test_app(db);
    start_session_at_start_time(&app).await;

    for authorization in [
        None,
        Some(""),
        Some("Bearer"),
        Some("Bearer "),
        Some("Basic YW5AZXhhbXBsZS5jb206RGFsYXRAMjAyNg=="),
        Some("Bearer not-a-real-token"),
    ] {
        let response = app
            .send_with_authorization("GET", "/auth/session", authorization)
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "authorization {authorization:?}"
        );
        assert_unauthenticated(&response);
    }
}
