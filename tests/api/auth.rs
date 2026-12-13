mod change_password;
mod forgot_password;
mod login;
mod logout;
mod register;
mod resend_verification;
mod reset_password;
mod response_timing;
mod schema;
mod server_busy;
mod session;
mod verify_email;

use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use dreamday_backend::infra::mailer::Email;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::helpers::{TestApp, TestResponse};

const VERIFY_LINK_MARKER: &str = "/verify-email?token=";
const RESET_LINK_MARKER: &str = "/reset-password?token=";

async fn register_account(app: &TestApp, email: &str) -> TestResponse {
    register_account_as(app, email, "An").await
}

async fn register_account_as(app: &TestApp, email: &str, display_name: &str) -> TestResponse {
    app.post_json(
        "/auth/register",
        "en",
        json!({ "email": email, "password": "Dalat@2026", "display_name": display_name }),
    )
    .await
}

pub(crate) async fn register_verified_account(app: &TestApp, email: &str) {
    register_verified_account_as(app, email, "An").await;
}

pub(crate) async fn register_verified_account_as(app: &TestApp, email: &str, display_name: &str) {
    let before = app.mailer.sent().len();
    register_account_as(app, email, display_name).await;
    let emails = app.wait_for_emails(before + 1).await;
    let response = verify_email(
        app,
        &extract_link_token(&emails[before], VERIFY_LINK_MARKER),
    )
    .await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
}

async fn login(app: &TestApp, email: &str, password: &str) -> TestResponse {
    app.post_json(
        "/auth/login",
        "en",
        json!({ "email": email, "password": password }),
    )
    .await
}

pub(crate) async fn start_session(app: &TestApp, email: &str) -> String {
    let response = login(app, email, "Dalat@2026").await;
    assert_eq!(response.status, StatusCode::OK);
    response.json()["token"].as_str().unwrap().to_string()
}

async fn check_session(app: &TestApp, token: &str) -> TestResponse {
    app.send_with_authorization("GET", "/auth/session", Some(&format!("Bearer {token}")))
        .await
}

async fn logout(app: &TestApp, token: &str) -> TestResponse {
    app.send_with_authorization("POST", "/auth/logout", Some(&format!("Bearer {token}")))
        .await
}

pub(crate) fn assert_unauthenticated(response: &TestResponse) {
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    assert_eq!(response.json(), json!({ "code": "unauthenticated" }));
}

async fn resend_verification(app: &TestApp, email: &str) -> TestResponse {
    app.post_json("/auth/resend-verification", "en", json!({ "email": email }))
        .await
}

async fn verify_email(app: &TestApp, token: &str) -> TestResponse {
    app.post_json("/auth/verify-email", "en", json!({ "token": token }))
        .await
}

async fn forgot_password(app: &TestApp, email: &str) -> TestResponse {
    app.post_json("/auth/forgot-password", "en", json!({ "email": email }))
        .await
}

async fn reset_password(app: &TestApp, token: &str, password: &str) -> TestResponse {
    app.post_json(
        "/auth/reset-password",
        "en",
        json!({ "token": token, "password": password }),
    )
    .await
}

fn extract_link_token(email: &Email, marker: &str) -> String {
    let (_, rest) = email
        .body
        .split_once(marker)
        .unwrap_or_else(|| panic!("the email contains a {marker} link"));
    rest.split_whitespace()
        .next()
        .expect("the link has a token")
        .to_string()
}

pub(crate) async fn assert_stored_nowhere(app: &TestApp, plaintexts: &[&str]) {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name::text FROM information_schema.tables WHERE table_schema = 'public'",
    )
    .fetch_all(&app.db)
    .await
    .unwrap();
    for table in tables {
        let rows: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT row_to_json(t)::text FROM {table} t"
        )))
        .fetch_all(&app.db)
        .await
        .unwrap();
        for row in rows {
            for plaintext in plaintexts {
                let hex: String = plaintext
                    .bytes()
                    .map(|byte| format!("{byte:02x}"))
                    .collect();
                assert!(!row.contains(plaintext), "{table} stores {plaintext}");
                assert!(!row.contains(&hex), "{table} stores {plaintext} as bytes");
            }
        }
    }
}

#[derive(Debug, PartialEq, sqlx::FromRow)]
struct SessionTimes {
    last_used_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    revoked_at: Option<DateTime<Utc>>,
}

async fn get_session_times(app: &TestApp, token: &str) -> SessionTimes {
    sqlx::query_as(
        "SELECT last_used_at, expires_at, revoked_at FROM sessions WHERE token_hash = $1",
    )
    .bind(Sha256::digest(token.as_bytes()).to_vec())
    .fetch_one(&app.db)
    .await
    .unwrap()
}

async fn get_email_verified_at(app: &TestApp) -> Option<DateTime<Utc>> {
    sqlx::query_scalar("SELECT email_verified_at FROM users")
        .fetch_one(&app.db)
        .await
        .unwrap()
}
