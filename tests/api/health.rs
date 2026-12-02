use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

use crate::helpers;

fn build_app() -> helpers::TestApp {
    let unreachable_db = PgPool::connect_lazy("postgres://127.0.0.1:1/unused").unwrap();
    helpers::build_test_app(unreachable_db)
}

#[tokio::test]
async fn health_returns_200_with_status_ok() {
    let response = build_app().get("/health").await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.json(), json!({ "status": "ok" }));
}

#[tokio::test]
async fn unknown_path_returns_404_with_a_code() {
    let response = build_app().get("/no-such-path").await;

    assert_eq!(response.status, StatusCode::NOT_FOUND);
    assert_eq!(response.json(), json!({ "code": "not_found" }));
}
