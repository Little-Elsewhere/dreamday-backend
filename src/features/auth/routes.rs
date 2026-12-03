use axum::Router;
use axum::routing::post;

use crate::app::AppState;
use crate::features::auth::handlers;

pub(crate) fn router() -> Router<AppState> {
    Router::new().route("/register", post(handlers::register))
}
