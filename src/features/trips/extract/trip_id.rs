use axum::extract::{FromRequestParts, Path};
use axum::http::request::Parts;
use uuid::Uuid;

use crate::http::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TripId(pub(crate) Uuid);

impl<S: Send + Sync> FromRequestParts<S> for TripId {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<TripId, AppError> {
        let Path(id) = Path::<String>::from_request_parts(parts, state)
            .await
            .map_err(|_| AppError::NotFound)?;
        parse_trip_id(&id).ok_or(AppError::NotFound)
    }
}

fn parse_trip_id(value: &str) -> Option<TripId> {
    Uuid::try_parse(value).ok().map(TripId)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_uuid_is_a_trip_id() {
        let id = "01900000-0000-7000-8000-000000000000";

        assert_eq!(parse_trip_id(id), Some(TripId(id.parse().unwrap())));
    }

    #[test]
    fn anything_else_is_not() {
        for value in ["", "abc", "01900000-0000-7000-8000"] {
            assert_eq!(parse_trip_id(value), None, "{value}");
        }
    }
}
