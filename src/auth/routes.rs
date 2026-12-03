use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;

use crate::app::AppState;
use crate::auth::dto::RegisterRequest;
use crate::auth::model::Registration;
use crate::auth::service;
use crate::shared::error::AppError;
use crate::shared::extract::AppJson;
use crate::shared::locale::Locale;

pub fn router() -> Router<AppState> {
    Router::new().route("/auth/register", post(register))
}

async fn register(
    State(state): State<AppState>,
    locale: Locale,
    AppJson(request): AppJson<RegisterRequest>,
) -> Result<StatusCode, AppError> {
    let registration = Registration::try_from(request)?;
    service::register(&state, registration, locale).await?;
    Ok(StatusCode::ACCEPTED)
}
