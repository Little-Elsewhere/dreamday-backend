use axum::Router;
use axum::error_handling::HandleErrorLayer;
use tower::timeout::error::Elapsed;
use tower::{BoxError, ServiceBuilder};
use tower_http::trace::TraceLayer;

use crate::app::constants::REQUEST_TIMEOUT;
use crate::shared::error::AppError;

pub(super) fn apply<S>(router: Router<S>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.layer(
        ServiceBuilder::new()
            .layer(TraceLayer::new_for_http())
            .layer(HandleErrorLayer::new(convert_middleware_error))
            .timeout(REQUEST_TIMEOUT),
    )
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
    use std::time::Duration;

    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use axum::response::IntoResponse;
    use axum::routing::get;
    use tower::ServiceExt;

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn a_request_slower_than_30_seconds_times_out() {
        let router = apply(
            Router::new().route("/slow", get(|| tokio::time::sleep(Duration::from_secs(31)))),
        );
        let request = Request::get("/slow").body(Body::empty()).unwrap();

        let response = router.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::REQUEST_TIMEOUT);
    }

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
