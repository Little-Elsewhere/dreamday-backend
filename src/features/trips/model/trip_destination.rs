use unicode_normalization::UnicodeNormalization;

use crate::features::trips::constants::MAX_DESTINATION_LENGTH;
use crate::features::trips::error::TripFieldError;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TripDestination(String);

impl TripDestination {
    pub(crate) fn parse(value: Option<&str>) -> Result<Option<TripDestination>, TripFieldError> {
        let destination: String = value.unwrap_or_default().trim().nfc().collect();
        match destination.chars().count() {
            0 => Ok(None),
            length if length <= MAX_DESTINATION_LENGTH => Ok(Some(TripDestination(destination))),
            _ => Err(TripFieldError::DestinationLength),
        }
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blank_or_missing_destination_is_none() {
        assert_eq!(TripDestination::parse(None), Ok(None));
        assert_eq!(TripDestination::parse(Some("   ")), Ok(None));
    }

    #[test]
    fn a_destination_has_at_most_100_characters() {
        assert!(TripDestination::parse(Some(&"ễ".repeat(100))).is_ok());
        assert_eq!(
            TripDestination::parse(Some(&"a".repeat(101))),
            Err(TripFieldError::DestinationLength)
        );
    }
}
