use axum::Json;
use axum::extract::State;

use crate::app::AppState;
use crate::features::auth::dto::{LoginRequest, LoginResponse};
use crate::features::auth::model::Credentials;
use crate::features::auth::service;
use crate::http::error::AppError;
use crate::http::extract::AppJson;

pub(crate) async fn login(
    State(state): State<AppState>,
    AppJson(request): AppJson<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    let credentials = Credentials::try_from(request)?;
    let token = service::login(&state, credentials).await?;
    Ok(Json(LoginResponse { token }))
}
