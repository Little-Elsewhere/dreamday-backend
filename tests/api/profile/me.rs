use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::auth::{
    assert_stored_nowhere, assert_unauthenticated, register_verified_account,
    register_verified_account_as, start_session,
};
use crate::helpers;
use crate::helpers::{TestApp, TestResponse};

async fn get_me(app: &TestApp, token: &str) -> TestResponse {
    app.send_with_authorization("GET", "/me", Some(&format!("Bearer {token}")))
        .await
}

async fn rename(app: &TestApp, token: &str, body: Value) -> TestResponse {
    app.send_json_with_authorization("PATCH", "/me", &format!("Bearer {token}"), body)
        .await
}

async fn get_user_id(app: &TestApp, email: &str) -> String {
    let token = start_session(app, email).await;
    get_me(app, &token).await.json()["id"]
        .as_str()
        .unwrap()
        .to_string()
}

#[sqlx::test]
async fn user_profile_s1_shows_the_email_name_avatar_and_creation_date(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account_as(&app, "an@example.com", "Nguyễn Văn An").await;
    let token = start_session(&app, "an@example.com").await;

    let response = get_me(&app, &token).await;

    assert_eq!(response.status, StatusCode::OK);
    let body = response.json();
    let id = body["id"].as_str().expect("the id is a string");
    assert_eq!(
        body,
        json!({
            "id": id,
            "email": "an@example.com",
            "display_name": "Nguyễn Văn An",
            "avatar_url": null,
            "created_at": "2026-01-15T09:00:00Z",
        })
    );
}

#[sqlx::test]
async fn user_profile_s2_the_profile_needs_a_session(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = get_me(&app, "not-a-session").await;

    assert_unauthenticated(&response);
}

#[sqlx::test]
async fn user_profile_s3_a_new_name_is_trimmed_and_saved(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let token = start_session(&app, "an@example.com").await;

    let response = rename(&app, &token, json!({ "display_name": "  Bình Nguyễn  " })).await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.json()["display_name"], "Bình Nguyễn");
    assert_eq!(
        get_me(&app, &token).await.json()["display_name"],
        "Bình Nguyễn"
    );
}

#[sqlx::test]
async fn user_profile_s4_an_empty_or_too_long_name_is_rejected(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    let token = start_session(&app, "an@example.com").await;

    for name in ["", "   ", &"a".repeat(51)] {
        let response = rename(&app, &token, json!({ "display_name": name })).await;

        assert_eq!(
            response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{name:?}"
        );
        assert_eq!(
            response.json(),
            json!({ "code": "validation_failed", "fields": { "display_name": ["display_name_length"] } })
        );
    }
    assert_eq!(get_me(&app, &token).await.json()["display_name"], "An");
}

#[sqlx::test]
async fn user_profile_s5_nobody_can_rename_another_user(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account(&app, "an@example.com").await;
    register_verified_account_as(&app, "binh@example.com", "Bình").await;
    let an_id = get_user_id(&app, "an@example.com").await;
    let binh = start_session(&app, "binh@example.com").await;

    let by_body = rename(
        &app,
        &binh,
        json!({ "id": an_id, "user_id": an_id, "display_name": "Hacked" }),
    )
    .await;
    let by_path = app
        .send_json_with_authorization(
            "PATCH",
            &format!("/users/{an_id}"),
            &format!("Bearer {binh}"),
            json!({ "display_name": "Hacked" }),
        )
        .await;

    assert_eq!(by_body.json()["display_name"], "Hacked");
    assert_eq!(by_path.status, StatusCode::NOT_FOUND);
    let an = start_session(&app, "an@example.com").await;
    assert_eq!(get_me(&app, &an).await.json()["display_name"], "An");
}

#[sqlx::test]
async fn user_profile_s15_names_are_never_stored_in_plain_text(db: PgPool) {
    let app = helpers::build_test_app(db);
    register_verified_account_as(&app, "an@example.com", "Nguyễn Văn An").await;
    let token = start_session(&app, "an@example.com").await;

    rename(&app, &token, json!({ "display_name": "Bình Nguyễn" })).await;

    assert_stored_nowhere(&app, &["Nguyễn Văn An", "Bình Nguyễn"]).await;
    assert_eq!(
        get_me(&app, &token).await.json()["display_name"],
        "Bình Nguyễn"
    );
}
