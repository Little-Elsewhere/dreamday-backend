use crate::http::error::AppError;
use crate::http::validation::FieldErrors;
use crate::infra::cpu_limiter::CpuLimitError;
use crate::shared::crypto::CryptoError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::IntoStaticStr)]
#[strum(serialize_all = "snake_case")]
pub(crate) enum AuthFieldError {
    EmailInvalid,
    PasswordLength,
    PasswordMissingUppercase,
    PasswordMissingLowercase,
    PasswordMissingDigit,
    PasswordMissingSpecial,
    PasswordIncorrect,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum AuthError {
    #[error("the email token is invalid")]
    TokenInvalid,
    #[error("the email token has expired")]
    TokenExpired,
    #[error("the email or password is wrong")]
    InvalidCredentials,
    #[error("the email has not been verified")]
    EmailNotVerified,
    #[error("the current password is wrong")]
    PasswordIncorrect,
    #[error("login is locked for this email")]
    LoginLocked,
    #[error("the request has no valid session")]
    Unauthenticated,
    #[error("no CPU slot became free in time")]
    ServerBusy,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error(transparent)]
    PasswordHash(#[from] argon2::password_hash::Error),
    #[error(transparent)]
    Template(#[from] askama::Error),
    #[error(transparent)]
    Join(#[from] tokio::task::JoinError),
    #[error(transparent)]
    Crypto(#[from] CryptoError),
}

impl From<CpuLimitError> for AuthError {
    fn from(error: CpuLimitError) -> AuthError {
        match error {
            CpuLimitError::Busy => AuthError::ServerBusy,
            CpuLimitError::Join(error) => AuthError::Join(error),
        }
    }
}

impl From<AuthError> for AppError {
    fn from(error: AuthError) -> AppError {
        match error {
            AuthError::TokenInvalid => AppError::BadRequest("token_invalid"),
            AuthError::TokenExpired => AppError::BadRequest("token_expired"),
            AuthError::InvalidCredentials => AppError::Unauthorized("invalid_credentials"),
            AuthError::EmailNotVerified => AppError::Forbidden("email_not_verified"),
            AuthError::PasswordIncorrect => AppError::Validation(FieldErrors::single(
                "current_password",
                [AuthFieldError::PasswordIncorrect],
            )),
            AuthError::LoginLocked => AppError::TooManyRequests("login_locked"),
            AuthError::Unauthenticated => AppError::Unauthorized("unauthenticated"),
            AuthError::ServerBusy => AppError::ServerBusy,
            AuthError::Database(error) => AppError::from(error),
            AuthError::PasswordHash(_)
            | AuthError::Template(_)
            | AuthError::Join(_)
            | AuthError::Crypto(_) => AppError::Internal(Box::new(error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use axum::response::IntoResponse;

    use super::*;

    #[test]
    fn field_error_codes_are_snake_case_strings() {
        let codes: Vec<&'static str> = [
            AuthFieldError::EmailInvalid,
            AuthFieldError::PasswordLength,
            AuthFieldError::PasswordMissingUppercase,
            AuthFieldError::PasswordMissingLowercase,
            AuthFieldError::PasswordMissingDigit,
            AuthFieldError::PasswordMissingSpecial,
            AuthFieldError::PasswordIncorrect,
        ]
        .into_iter()
        .map(Into::into)
        .collect();

        assert_eq!(
            codes,
            [
                "email_invalid",
                "password_length",
                "password_missing_uppercase",
                "password_missing_lowercase",
                "password_missing_digit",
                "password_missing_special",
                "password_incorrect",
            ]
        );
    }

    #[test]
    fn a_database_error_becomes_internal_error() {
        let error = AuthError::Database(sqlx::Error::RowNotFound);

        let response = AppError::from(error).into_response();

        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }
}
