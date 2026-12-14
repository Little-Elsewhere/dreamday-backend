mod create;
mod schema;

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
