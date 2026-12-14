use axum::Router;
use axum::routing::post;

use crate::app::AppState;
use crate::features::trips::handlers;

pub(crate) fn router() -> Router<AppState> {
    Router::new().route("/trips", post(handlers::create_trip))
}
