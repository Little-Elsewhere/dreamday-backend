use axum::extract::State;
use axum::http::StatusCode;

use crate::app::AppState;
use crate::features::auth::extract::CurrentUser;
use crate::features::auth::service;
use crate::http::error::AppError;

pub(crate) async fn logout(
    State(state): State<AppState>,
    current_user: CurrentUser,
) -> Result<StatusCode, AppError> {
    service::logout(&state, current_user).await?;
    Ok(StatusCode::NO_CONTENT)
}
