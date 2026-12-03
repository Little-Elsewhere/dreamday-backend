use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;

use crate::app::AppState;
use crate::features::auth::dto::RegisterRequest;
use crate::features::auth::model::Registration;
use crate::features::auth::service;
use crate::http::error::AppError;
use crate::http::extract::AppJson;
use crate::shared::locale::Locale;

pub(crate) fn router() -> Router<AppState> {
    Router::new().route("/register", post(register))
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
