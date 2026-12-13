use unicode_normalization::UnicodeNormalization;

mod error;

use std::ops::RangeInclusive;

pub(crate) use error::DisplayNameError;

const DISPLAY_NAME_LENGTH: RangeInclusive<usize> = 1..=50;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DisplayName(String);

impl DisplayName {
    pub(crate) fn parse(value: &str) -> Result<DisplayName, Vec<DisplayNameError>> {
        let name: String = value.trim().nfc().collect();
        if DISPLAY_NAME_LENGTH.contains(&name.chars().count()) {
            Ok(DisplayName(name))
        } else {
            Err(vec![DisplayNameError::DisplayNameLength])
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
    fn display_name_is_trimmed_and_nfc_normalized() {
        let decomposed = " Nguye\u{302}\u{303}n An ";

        let name = DisplayName::parse(decomposed).unwrap();

        assert_eq!(name.as_str(), "Nguyễn An");
    }

    #[test]
    fn display_name_must_have_1_to_50_characters() {
        assert!(DisplayName::parse(&"ễ".repeat(50)).is_ok());
        for name in ["", "   ", &"a".repeat(51)] {
            assert_eq!(
                DisplayName::parse(name).unwrap_err(),
                vec![DisplayNameError::DisplayNameLength],
                "{name}"
            );
        }
    }
}
