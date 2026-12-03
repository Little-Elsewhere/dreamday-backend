use axum::Router;

use crate::app::AppState;
use crate::app::middleware;
use crate::shared::error::AppError;
use crate::{auth, health};

pub fn build_router(state: AppState) -> Router {
    let routes = Router::new()
        .merge(health::router())
        .merge(auth::router())
        .fallback(respond_not_found);
    middleware::apply(routes).with_state(state)
}

async fn respond_not_found() -> AppError {
    AppError::NotFound
}
