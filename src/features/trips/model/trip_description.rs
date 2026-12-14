use unicode_normalization::UnicodeNormalization;

use crate::features::trips::constants::MAX_DESCRIPTION_LENGTH;
use crate::features::trips::error::TripFieldError;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TripDescription(String);

impl TripDescription {
    pub(crate) fn parse(value: Option<&str>) -> Result<Option<TripDescription>, TripFieldError> {
        let description: String = value.unwrap_or_default().trim().nfc().collect();
        match description.chars().count() {
            0 => Ok(None),
            length if length <= MAX_DESCRIPTION_LENGTH => Ok(Some(TripDescription(description))),
            _ => Err(TripFieldError::DescriptionLength),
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
    fn a_blank_or_missing_description_is_none() {
        assert_eq!(TripDescription::parse(None), Ok(None));
        assert_eq!(TripDescription::parse(Some("\n ")), Ok(None));
    }

    #[test]
    fn a_description_keeps_inner_line_breaks_and_has_at_most_2000_characters() {
        assert_eq!(
            TripDescription::parse(Some(" Ngày 1\nNgày 2 "))
                .unwrap()
                .unwrap()
                .as_str(),
            "Ngày 1\nNgày 2"
        );
        assert!(TripDescription::parse(Some(&"ễ".repeat(2000))).is_ok());
        assert_eq!(
            TripDescription::parse(Some(&"a".repeat(2001))),
            Err(TripFieldError::DescriptionLength)
        );
    }
}
