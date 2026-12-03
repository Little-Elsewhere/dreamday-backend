use unicode_normalization::UnicodeNormalization;

use crate::features::auth::constants::DISPLAY_NAME_LENGTH;
use crate::http::validation::FieldErrorCode;

#[derive(Debug, Clone, PartialEq)]
pub struct DisplayName(String);

impl DisplayName {
    pub fn parse(value: &str) -> Result<DisplayName, Vec<FieldErrorCode>> {
        let name: String = value.trim().nfc().collect();
        if DISPLAY_NAME_LENGTH.contains(&name.chars().count()) {
            Ok(DisplayName(name))
        } else {
            Err(vec![FieldErrorCode::DisplayNameLength])
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::validation::FieldErrorCode::DisplayNameLength;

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
                vec![DisplayNameLength],
                "{name}"
            );
        }
    }
}
