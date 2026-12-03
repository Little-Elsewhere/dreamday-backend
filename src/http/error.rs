use std::collections::BTreeMap;
use std::error::Error;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldErrorCode {
    EmailInvalid,
    DisplayNameLength,
    PasswordLength,
    PasswordMissingUppercase,
    PasswordMissingLowercase,
    PasswordMissingDigit,
    PasswordMissingSpecial,
}

pub type FieldErrors = BTreeMap<&'static str, Vec<FieldErrorCode>>;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("not found")]
    NotFound,
    #[error("request body could not be read")]
    InvalidBody,
    #[error("request body is too large")]
    PayloadTooLarge,
    #[error("request took too long")]
    RequestTimeout,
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

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> AppError {
        AppError::Internal(Box::new(error))
    }
}

impl From<askama::Error> for AppError {
    fn from(error: askama::Error) -> AppError {
        AppError::Internal(Box::new(error))
    }
}

impl From<argon2::password_hash::Error> for AppError {
    fn from(error: argon2::password_hash::Error) -> AppError {
        AppError::Internal(Box::new(error))
    }
}

impl From<tokio::task::JoinError> for AppError {
    fn from(error: tokio::task::JoinError) -> AppError {
        AppError::Internal(Box::new(error))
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
            AppError::InvalidBody => (StatusCode::BAD_REQUEST, "invalid_body", None),
            AppError::PayloadTooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "payload_too_large", None),
            AppError::RequestTimeout => (StatusCode::REQUEST_TIMEOUT, "request_timeout", None),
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
    fn field_error_codes_serialize_as_snake_case_strings() {
        let codes = vec![
            FieldErrorCode::EmailInvalid,
            FieldErrorCode::DisplayNameLength,
            FieldErrorCode::PasswordLength,
            FieldErrorCode::PasswordMissingUppercase,
            FieldErrorCode::PasswordMissingLowercase,
            FieldErrorCode::PasswordMissingDigit,
            FieldErrorCode::PasswordMissingSpecial,
        ];

        assert_eq!(
            serde_json::to_value(codes).unwrap(),
            serde_json::json!([
                "email_invalid",
                "display_name_length",
                "password_length",
                "password_missing_uppercase",
                "password_missing_lowercase",
                "password_missing_digit",
                "password_missing_special",
            ])
        );
    }
}
