use axum::Router;
use axum::routing::get;

use crate::app::AppState;
use crate::features::trips::handlers;

pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/trips",
            get(handlers::list_trips).post(handlers::create_trip),
        )
        .route("/trips/{id}", get(handlers::get_trip))
        .route("/public/trips/{id}", get(handlers::get_public_trip))
}
