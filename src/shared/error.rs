use std::collections::BTreeMap;

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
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
    #[error("validation failed")]
    Validation(FieldErrors),
    #[error("internal error: {0}")]
    Internal(String),
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> AppError {
        AppError::Internal(error.to_string())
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
            AppError::Validation(fields) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation_failed",
                Some(fields),
            ),
            AppError::Internal(detail) => {
                tracing::error!(detail, "internal error");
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
