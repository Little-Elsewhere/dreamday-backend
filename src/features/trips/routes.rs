use axum::Router;
use axum::routing::{get, post, put};

use crate::app::AppState;
use crate::features::trips::handlers;

pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/trips",
            get(handlers::list_trips).post(handlers::create_trip),
        )
        .route("/trips/deleted", get(handlers::list_deleted_trips))
        .route(
            "/trips/{id}",
            get(handlers::get_trip)
                .put(handlers::update_trip)
                .delete(handlers::delete_trip),
        )
        .route("/trips/{id}/visibility", put(handlers::change_visibility))
        .route("/trips/{id}/restore", post(handlers::restore_trip))
        .route("/public/trips/{id}", get(handlers::get_public_trip))
}
