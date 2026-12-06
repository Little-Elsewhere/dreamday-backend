mod register;
mod resend_verification;
mod schema;
mod verify_email;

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

async fn get_email_verified_at(app: &TestApp) -> Option<chrono::DateTime<chrono::Utc>> {
    sqlx::query_scalar("SELECT email_verified_at FROM users")
        .fetch_one(&app.db)
        .await
        .unwrap()
}
