use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::{Json, Router};

use crate::auth::dto::RegisterRequest;
use crate::auth::model::Locale;
use crate::auth::service;
use crate::shared::error::AppError;
use crate::shared::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/auth/register", post(register))
}

async fn register(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<RegisterRequest>,
) -> Result<StatusCode, AppError> {
    service::register(&state, request, Locale::from_headers(&headers)).await?;
    Ok(StatusCode::ACCEPTED)
}
