use axum::Router;
use axum::routing::post;

use crate::app::AppState;
use crate::features::auth::handlers;

pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route("/login", post(handlers::login))
        .route("/register", post(handlers::register))
        .route("/verify-email", post(handlers::verify_email))
        .route("/resend-verification", post(handlers::resend_verification))
}
