use axum::Json;
use axum::body::Bytes;
use axum::extract::State;
use axum::extract::rejection::BytesRejection;
use axum::http::StatusCode;

use crate::app::AppState;
use crate::features::auth::{self, CurrentUser};
use crate::features::profile::dto::{MeResponse, UpdateMeRequest};
use crate::features::profile::service;
use crate::http::error::AppError;
use crate::http::extract::AppJson;
use crate::shared::display_name::DisplayName;

pub(crate) async fn get_me(
    State(state): State<AppState>,
    current_user: CurrentUser,
) -> Result<Json<MeResponse>, AppError> {
    let account = auth::get_account(&state, current_user.user_id).await?;
    Ok(Json(MeResponse::new(
        account,
        &state.config.media_public_url,
    )))
}

pub(crate) async fn update_me(
    State(state): State<AppState>,
    current_user: CurrentUser,
    AppJson(request): AppJson<UpdateMeRequest>,
) -> Result<Json<MeResponse>, AppError> {
    let display_name = DisplayName::try_from(request)?;
    let account = auth::rename_account(&state, current_user.user_id, display_name).await?;
    Ok(Json(MeResponse::new(
        account,
        &state.config.media_public_url,
    )))
}

pub(crate) async fn replace_avatar(
    State(state): State<AppState>,
    current_user: CurrentUser,
    upload: Result<Bytes, BytesRejection>,
) -> Result<Json<MeResponse>, AppError> {
    let upload = upload.map_err(|rejection| {
        if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
            AppError::PayloadTooLarge
        } else {
            AppError::InvalidBody
        }
    })?;
    let account = service::replace_avatar(&state, current_user, upload).await?;
    Ok(Json(MeResponse::new(
        account,
        &state.config.media_public_url,
    )))
}

pub(crate) async fn remove_avatar(
    State(state): State<AppState>,
    current_user: CurrentUser,
) -> Result<Json<MeResponse>, AppError> {
    let account = service::remove_avatar(&state, current_user).await?;
    Ok(Json(MeResponse::new(
        account,
        &state.config.media_public_url,
    )))
}
