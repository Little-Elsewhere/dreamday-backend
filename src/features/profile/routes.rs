use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::{get, put};

use crate::app::AppState;
use crate::features::profile::constants::MAX_AVATAR_UPLOAD_BYTES;
use crate::features::profile::handlers;

pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route("/me", get(handlers::get_me).patch(handlers::update_me))
        .route(
            "/me/avatar",
            put(handlers::replace_avatar)
                .delete(handlers::remove_avatar)
                .layer(DefaultBodyLimit::max(MAX_AVATAR_UPLOAD_BYTES)),
        )
}
