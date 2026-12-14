use std::error::Error;

use axum::Json;
use axum::extract::rejection::{BytesRejection, JsonRejection};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::http::validation::FieldErrors;

#[derive(Debug, thiserror::Error)]
pub(crate) enum AppError {
    #[error("not found")]
    NotFound,
    #[error("bad request: {0}")]
    BadRequest(&'static str),
    #[error("unauthorized: {0}")]
    Unauthorized(&'static str),
    #[error("forbidden: {0}")]
    Forbidden(&'static str),
    #[error("too many requests: {0}")]
    TooManyRequests(&'static str),
    #[error("request body could not be read")]
    InvalidBody,
    #[error("request body is too large")]
    PayloadTooLarge,
    #[error("request took too long")]
    RequestTimeout,
    #[error("the server is too busy to take the request")]
    ServerBusy,
    #[error("validation failed")]
    Validation(FieldErrors),
    #[error("internal error: {0}")]
    Internal(Box<dyn Error + Send + Sync>),
}

impl From<FieldErrors> for AppError {
    fn from(errors: FieldErrors) -> AppError {
        AppError::Validation(errors)
    }
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> AppError {
        match error {
            sqlx::Error::PoolTimedOut => AppError::ServerBusy,
            error => AppError::Internal(Box::new(error)),
        }
    }
}

impl From<JsonRejection> for AppError {
    fn from(rejection: JsonRejection) -> AppError {
        tracing::debug!(%rejection, "request body could not be read");
        if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
            AppError::PayloadTooLarge
        } else {
            AppError::InvalidBody
        }
    }
}

impl From<BytesRejection> for AppError {
    fn from(rejection: BytesRejection) -> AppError {
        if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
            AppError::PayloadTooLarge
        } else {
            AppError::InvalidBody
        }
    }
}

#[derive(Serialize)]
struct ErrorBody {
    code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    fields: Option<FieldErrors>,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, fields) = match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "not_found", None),
            AppError::BadRequest(code) => (StatusCode::BAD_REQUEST, code, None),
            AppError::Unauthorized(code) => (StatusCode::UNAUTHORIZED, code, None),
            AppError::Forbidden(code) => (StatusCode::FORBIDDEN, code, None),
            AppError::TooManyRequests(code) => (StatusCode::TOO_MANY_REQUESTS, code, None),
            AppError::InvalidBody => (StatusCode::BAD_REQUEST, "invalid_body", None),
            AppError::PayloadTooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "payload_too_large", None),
            AppError::RequestTimeout => (StatusCode::REQUEST_TIMEOUT, "request_timeout", None),
            AppError::ServerBusy => (StatusCode::SERVICE_UNAVAILABLE, "server_busy", None),
            AppError::Validation(fields) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation_failed",
                Some(fields),
            ),
            AppError::Internal(source) => {
                let source: &(dyn Error + 'static) = &*source;
                tracing::error!(error = source, "internal error");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal_error", None)
            }
        };

        (status, Json(ErrorBody { code, fields })).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pool_timeout_becomes_server_busy() {
        let response = AppError::from(sqlx::Error::PoolTimedOut).into_response();

        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }
}
