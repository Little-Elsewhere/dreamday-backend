mod common;

use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

fn app() -> common::TestApp {
    let unreachable_db = PgPool::connect_lazy("postgres://127.0.0.1:1/unused").unwrap();
    common::test_app(unreachable_db)
}

#[tokio::test]
async fn health_returns_200_with_status_ok() {
    let response = app().get("/health").await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.json(), json!({ "status": "ok" }));
}

#[tokio::test]
async fn unknown_path_returns_404_with_a_code() {
    let response = app().get("/no-such-path").await;

    assert_eq!(response.status, StatusCode::NOT_FOUND);
    assert_eq!(response.json(), json!({ "code": "not_found" }));
}
