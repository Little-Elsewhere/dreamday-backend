use axum::Router;
use axum::routing::{get, post};

use crate::app::AppState;
use crate::features::auth::handlers;

pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route("/login", post(handlers::login))
        .route("/logout", post(handlers::logout))
        .route("/register", post(handlers::register))
        .route("/verify-email", post(handlers::verify_email))
        .route("/resend-verification", post(handlers::resend_verification))
        .route("/session", get(handlers::session))
        .route("/forgot-password", post(handlers::forgot_password))
        .route("/reset-password", post(handlers::reset_password))
        .route("/change-password", post(handlers::change_password))
}
