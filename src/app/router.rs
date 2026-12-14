use axum::Router;

use crate::app::AppState;
use crate::app::middleware;
use crate::features::{auth, health, profile, trips};
use crate::http::error::AppError;

pub fn build_router(state: AppState) -> Router {
    let routes = Router::new()
        .merge(health::router())
        .nest("/auth", auth::router())
        .merge(profile::router())
        .merge(trips::router())
        .fallback(respond_not_found);
    middleware::apply(routes).with_state(state)
}

async fn respond_not_found() -> AppError {
    AppError::NotFound
}
