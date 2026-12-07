mod login;
mod register;
mod resend_verification;
mod schema;
mod verify_email;

use axum::http::StatusCode;
use dreamday_backend::infra::mailer::Email;
use serde_json::json;

use crate::helpers::{TestApp, TestResponse};

const VERIFY_LINK_MARKER: &str = "/verify-email?token=";

async fn register_account(app: &TestApp, email: &str) -> TestResponse {
    app.post_json(
        "/auth/register",
        "en",
        json!({ "email": email, "password": "Dalat@2026", "display_name": "An" }),
    )
    .await
}

async fn register_verified_account(app: &TestApp, email: &str) {
    let before = app.mailer.sent().len();
    register_account(app, email).await;
    let emails = app.wait_for_emails(before + 1).await;
    let response = verify_email(app, &extract_verification_token(&emails[before])).await;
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

async fn resend_verification(app: &TestApp, email: &str) -> TestResponse {
    app.post_json("/auth/resend-verification", "en", json!({ "email": email }))
        .await
}

async fn verify_email(app: &TestApp, token: &str) -> TestResponse {
    app.post_json("/auth/verify-email", "en", json!({ "token": token }))
        .await
}

fn extract_verification_token(email: &Email) -> String {
    let (_, rest) = email
        .body
        .split_once(VERIFY_LINK_MARKER)
        .expect("the email contains a verification link");
    rest.split_whitespace()
        .next()
        .expect("the verification link has a token")
        .to_string()
}

async fn assert_stored_nowhere(app: &TestApp, plaintexts: &[&str]) {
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

async fn get_email_verified_at(app: &TestApp) -> Option<chrono::DateTime<chrono::Utc>> {
    sqlx::query_scalar("SELECT email_verified_at FROM users")
        .fetch_one(&app.db)
        .await
        .unwrap()
}
