use axum::extract::State;
use axum::http::StatusCode;

use crate::app::AppState;
use crate::features::auth::dto::VerifyEmailRequest;
use crate::features::auth::service;
use crate::http::error::AppError;
use crate::http::extract::AppJson;

pub(crate) async fn verify_email(
    State(state): State<AppState>,
    AppJson(request): AppJson<VerifyEmailRequest>,
) -> Result<StatusCode, AppError> {
    service::verify_email(&state, &request.token).await?;
    Ok(StatusCode::NO_CONTENT)
}
