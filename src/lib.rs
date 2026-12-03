pub mod app;
mod auth;
pub mod health;
pub mod shared;

use std::time::Duration;

use axum::Router;
use axum::error_handling::HandleErrorLayer;
use tower::timeout::error::Elapsed;
use tower::{BoxError, ServiceBuilder};
use tower_http::trace::TraceLayer;

use crate::shared::error::AppError;
use crate::shared::state::AppState;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .merge(health::router())
        .merge(auth::router())
        .fallback(respond_not_found)
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(HandleErrorLayer::new(convert_middleware_error))
                .timeout(REQUEST_TIMEOUT),
        )
        .with_state(state)
}

async fn respond_not_found() -> AppError {
    AppError::NotFound
}

async fn convert_middleware_error(error: BoxError) -> AppError {
    if error.is::<Elapsed>() {
        AppError::RequestTimeout
    } else {
        AppError::Internal(error)
    }
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use axum::response::IntoResponse;

    use super::*;

    #[tokio::test]
    async fn a_timed_out_request_becomes_request_timeout() {
        let response = convert_middleware_error(Box::new(Elapsed::new()))
            .await
            .into_response();

        assert_eq!(response.status(), StatusCode::REQUEST_TIMEOUT);
    }

    #[tokio::test]
    async fn any_other_middleware_error_is_internal() {
        let error: BoxError = "broken".into();

        let response = convert_middleware_error(error).await.into_response();

        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }
}
