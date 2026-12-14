use unicode_normalization::UnicodeNormalization;

use crate::features::trips::constants::TRIP_NAME_LENGTH;
use crate::features::trips::error::TripFieldError;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TripName(String);

impl TripName {
    pub(crate) fn parse(value: &str) -> Result<TripName, TripFieldError> {
        let name: String = value.trim().nfc().collect();
        if TRIP_NAME_LENGTH.contains(&name.chars().count()) {
            Ok(TripName(name))
        } else {
            Err(TripFieldError::NameLength)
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
    fn a_name_is_trimmed_and_nfc_normalized() {
        let name = TripName::parse("  Ho\u{302}\u{323}i An ").unwrap();

        assert_eq!(name.as_str(), "Hội An");
    }

    #[test]
    fn a_name_has_1_to_100_characters() {
        assert!(TripName::parse(&"ễ".repeat(100)).is_ok());
        for name in ["", "  ", &"a".repeat(101)] {
            assert_eq!(TripName::parse(name), Err(TripFieldError::NameLength));
        }
    }
}
