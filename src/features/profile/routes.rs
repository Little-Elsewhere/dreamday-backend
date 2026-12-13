use axum::Router;
use axum::routing::get;

use crate::app::AppState;
use crate::features::profile::handlers;

pub(crate) fn router() -> Router<AppState> {
    Router::new().route("/me", get(handlers::get_me).patch(handlers::update_me))
}
