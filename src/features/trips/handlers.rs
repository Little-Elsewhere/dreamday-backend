use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;

use crate::app::AppState;
use crate::features::auth::CurrentUser;
use crate::features::trips::dto::{
    PublicTripResponse, TripRequest, TripResponse, VisibilityRequest,
};
use crate::features::trips::extract::TripId;
use crate::features::trips::model::TripDetails;
use crate::features::trips::service;
use crate::http::error::AppError;
use crate::http::extract::AppJson;

pub(crate) async fn create_trip(
    State(state): State<AppState>,
    current_user: CurrentUser,
    AppJson(request): AppJson<TripRequest>,
) -> Result<(StatusCode, Json<TripResponse>), AppError> {
    let details = TripDetails::try_from(request)?;
    let trip = service::create_trip(&state, current_user.user_id, details).await?;
    Ok((StatusCode::CREATED, Json(TripResponse::from(trip))))
}

pub(crate) async fn list_trips(
    State(state): State<AppState>,
    current_user: CurrentUser,
) -> Result<Json<Vec<TripResponse>>, AppError> {
    let trips = service::list_trips(&state, current_user.user_id).await?;
    Ok(Json(trips.into_iter().map(TripResponse::from).collect()))
}

pub(crate) async fn list_deleted_trips(
    State(state): State<AppState>,
    current_user: CurrentUser,
) -> Result<Json<Vec<TripResponse>>, AppError> {
    let trips = service::list_deleted_trips(&state, current_user.user_id).await?;
    Ok(Json(trips.into_iter().map(TripResponse::from).collect()))
}

pub(crate) async fn get_trip(
    State(state): State<AppState>,
    current_user: CurrentUser,
    TripId(trip_id): TripId,
) -> Result<Json<TripResponse>, AppError> {
    let trip = service::get_trip(&state, trip_id, current_user.user_id).await?;
    Ok(Json(TripResponse::from(trip)))
}

pub(crate) async fn update_trip(
    State(state): State<AppState>,
    current_user: CurrentUser,
    TripId(trip_id): TripId,
    AppJson(request): AppJson<TripRequest>,
) -> Result<Json<TripResponse>, AppError> {
    let details = TripDetails::try_from(request)?;
    let trip = service::update_trip(&state, trip_id, current_user.user_id, details).await?;
    Ok(Json(TripResponse::from(trip)))
}

pub(crate) async fn change_visibility(
    State(state): State<AppState>,
    current_user: CurrentUser,
    TripId(trip_id): TripId,
    AppJson(request): AppJson<VisibilityRequest>,
) -> Result<Json<TripResponse>, AppError> {
    let trip =
        service::change_visibility(&state, trip_id, current_user.user_id, request.visibility)
            .await?;
    Ok(Json(TripResponse::from(trip)))
}

pub(crate) async fn delete_trip(
    State(state): State<AppState>,
    current_user: CurrentUser,
    TripId(trip_id): TripId,
) -> Result<StatusCode, AppError> {
    service::delete_trip(&state, trip_id, current_user.user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn restore_trip(
    State(state): State<AppState>,
    current_user: CurrentUser,
    TripId(trip_id): TripId,
) -> Result<Json<TripResponse>, AppError> {
    let trip = service::restore_trip(&state, trip_id, current_user.user_id).await?;
    Ok(Json(TripResponse::from(trip)))
}

pub(crate) async fn get_public_trip(
    State(state): State<AppState>,
    TripId(trip_id): TripId,
) -> Result<Json<PublicTripResponse>, AppError> {
    Ok(Json(service::get_public_trip(&state, trip_id).await?))
}
