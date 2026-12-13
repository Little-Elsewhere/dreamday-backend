use crate::features::auth::AuthError;
use crate::http::error::AppError;
use crate::http::validation::FieldErrors;
use crate::infra::cpu_limiter::CpuLimitError;
use crate::infra::storage::StorageError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::IntoStaticStr)]
#[strum(serialize_all = "snake_case")]
pub(crate) enum ProfileFieldError {
    AvatarUnsupportedFormat,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ProfileError {
    #[error("the upload is not a JPEG, PNG or WebP image")]
    UnsupportedImage,
    #[error("no CPU slot became free in time")]
    ServerBusy,
    #[error(transparent)]
    Auth(#[from] AuthError),
    #[error(transparent)]
    Storage(#[from] StorageError),
    #[error(transparent)]
    Join(#[from] tokio::task::JoinError),
}

impl From<CpuLimitError> for ProfileError {
    fn from(error: CpuLimitError) -> ProfileError {
        match error {
            CpuLimitError::Busy => ProfileError::ServerBusy,
            CpuLimitError::Join(error) => ProfileError::Join(error),
        }
    }
}

impl From<ProfileError> for AppError {
    fn from(error: ProfileError) -> AppError {
        match error {
            ProfileError::UnsupportedImage => AppError::Validation(FieldErrors::single(
                "avatar",
                [ProfileFieldError::AvatarUnsupportedFormat],
            )),
            ProfileError::ServerBusy => AppError::ServerBusy,
            ProfileError::Auth(error) => AppError::from(error),
            ProfileError::Storage(_) | ProfileError::Join(_) => AppError::Internal(Box::new(error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_error_codes_are_snake_case_strings() {
        let code: &'static str = ProfileFieldError::AvatarUnsupportedFormat.into();

        assert_eq!(code, "avatar_unsupported_format");
    }
}
