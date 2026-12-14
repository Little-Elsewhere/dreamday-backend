mod cover;
mod create;
mod edit;
mod schema;
mod trash;
mod view;

use serde_json::{Value, json};

use crate::auth::{register_verified_account_as, start_session};
use crate::helpers::{TestApp, TestResponse};

pub(crate) async fn sign_in_as(app: &TestApp, email: &str, display_name: &str) -> String {
    register_verified_account_as(app, email, display_name).await;
    start_session(app, email).await
}

pub(crate) fn trip_body() -> Value {
    json!({
        "name": "Đà Lạt mùa hoa",
        "destination": "Đà Lạt",
        "description": "Ngắm hoa mai anh đào",
        "start_date": "2027-01-10",
        "end_date": "2027-01-14",
        "default_timezone": "Asia/Ho_Chi_Minh",
        "currency": "VND",
    })
}

pub(crate) fn trip_body_with(changes: Value) -> Value {
    let mut body = trip_body();
    for (key, value) in changes.as_object().unwrap() {
        body[key] = value.clone();
    }
    body
}

pub(crate) async fn create_trip(app: &TestApp, token: &str, body: Value) -> TestResponse {
    app.post_json_with_authorization("/trips", &format!("Bearer {token}"), body)
        .await
}

pub(crate) fn assert_field_errors(response: &TestResponse, expected: Value) {
    assert_eq!(
        response.status,
        axum::http::StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        response.json(),
        json!({ "code": "validation_failed", "fields": expected })
    );
}

pub(crate) async fn create_trip_id(app: &TestApp, token: &str, changes: Value) -> String {
    let response = create_trip(app, token, trip_body_with(changes)).await;
    assert_eq!(response.status, axum::http::StatusCode::CREATED);
    response.json()["id"].as_str().unwrap().to_string()
}

pub(crate) async fn add_member(app: &TestApp, trip_id: &str, email: &str) {
    let token = start_session(app, email).await;
    let user_id: String = app
        .send_with_authorization("GET", "/me", Some(&format!("Bearer {token}")))
        .await
        .json()["id"]
        .as_str()
        .unwrap()
        .to_string();
    sqlx::query(
        "INSERT INTO trip_members (trip_id, user_id, role, created_at)
         VALUES ($1::uuid, $2::uuid, 'member', now())",
    )
    .bind(trip_id)
    .bind(user_id)
    .execute(&app.db)
    .await
    .unwrap();
}

pub(crate) async fn set_visibility_in_db(app: &TestApp, trip_id: &str, visibility: &str) {
    sqlx::query("UPDATE trips SET visibility = $2 WHERE id = $1::uuid")
        .bind(trip_id)
        .bind(visibility)
        .execute(&app.db)
        .await
        .unwrap();
}

pub(crate) async fn delete_in_db(app: &TestApp, trip_id: &str) {
    sqlx::query("UPDATE trips SET deleted_at = now() WHERE id = $1::uuid")
        .bind(trip_id)
        .execute(&app.db)
        .await
        .unwrap();
}

pub(crate) async fn get_as(app: &TestApp, path: &str, token: Option<&str>) -> TestResponse {
    let authorization = token.map(|token| format!("Bearer {token}"));
    app.send_with_authorization("GET", path, authorization.as_deref())
        .await
}

pub(crate) fn assert_not_found(response: &TestResponse) {
    assert_eq!(response.status, axum::http::StatusCode::NOT_FOUND);
    assert_eq!(response.json(), json!({ "code": "not_found" }));
}

pub(crate) async fn send_as(
    app: &TestApp,
    method: &str,
    path: &str,
    token: &str,
    body: Value,
) -> TestResponse {
    app.send_json_with_authorization(method, path, &format!("Bearer {token}"), body)
        .await
}

pub(crate) fn assert_owner_only(response: &TestResponse) {
    assert_eq!(response.status, axum::http::StatusCode::FORBIDDEN);
    assert_eq!(response.json(), json!({ "code": "trip_owner_only" }));
}
