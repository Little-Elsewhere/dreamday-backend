use axum::extract::State;
use axum::http::StatusCode;

use crate::app::AppState;
use crate::features::auth::dto::ResetPasswordRequest;
use crate::features::auth::model::PasswordReset;
use crate::features::auth::service;
use crate::http::error::AppError;
use crate::http::extract::AppJson;

pub(crate) async fn reset_password(
    State(state): State<AppState>,
    AppJson(request): AppJson<ResetPasswordRequest>,
) -> Result<StatusCode, AppError> {
    let password_reset = PasswordReset::try_from(request)?;
    service::reset_password(&state, password_reset).await?;
    Ok(StatusCode::NO_CONTENT)
}
