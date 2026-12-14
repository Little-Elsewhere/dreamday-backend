use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;

use crate::app::AppState;
use crate::features::auth::CurrentUser;
use crate::features::trips::dto::{TripRequest, TripResponse};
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
