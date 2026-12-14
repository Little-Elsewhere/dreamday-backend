use crate::features::auth::AuthError;
use crate::http::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::IntoStaticStr)]
#[strum(serialize_all = "snake_case")]
pub(crate) enum TripFieldError {
    NameLength,
    DestinationLength,
    DescriptionLength,
    EndDateBeforeStart,
    TripTooLong,
    TimezoneInvalid,
    CurrencyInvalid,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum TripError {
    #[error("the trip does not exist or is not visible to the caller")]
    NotFound,
    #[error("only the owner may do this")]
    OwnerOnly,
    #[error(transparent)]
    Auth(#[from] AuthError),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl From<TripError> for AppError {
    fn from(error: TripError) -> AppError {
        match error {
            TripError::NotFound => AppError::NotFound,
            TripError::OwnerOnly => AppError::Forbidden("trip_owner_only"),
            TripError::Auth(error) => AppError::from(error),
            TripError::Database(error) => AppError::from(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_error_codes_are_snake_case_strings() {
        let codes: Vec<&'static str> = [
            TripFieldError::NameLength,
            TripFieldError::DestinationLength,
            TripFieldError::DescriptionLength,
            TripFieldError::EndDateBeforeStart,
            TripFieldError::TripTooLong,
            TripFieldError::TimezoneInvalid,
            TripFieldError::CurrencyInvalid,
        ]
        .into_iter()
        .map(Into::into)
        .collect();

        assert_eq!(
            codes,
            [
                "name_length",
                "destination_length",
                "description_length",
                "end_date_before_start",
                "trip_too_long",
                "timezone_invalid",
                "currency_invalid",
            ]
        );
    }
}
