use std::fmt;

use unicode_normalization::UnicodeNormalization;

use crate::features::auth::constants::PASSWORD_LENGTH;
use crate::http::validation::FieldErrorCode;

pub struct Password(String);

impl fmt::Debug for Password {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Password(..)")
    }
}

impl Password {
    pub fn parse(value: &str) -> Result<Password, Vec<FieldErrorCode>> {
        let password: String = value.nfc().collect();
        let mut errors = Vec::new();
        if !PASSWORD_LENGTH.contains(&password.chars().count()) {
            errors.push(FieldErrorCode::PasswordLength);
        }
        if !password.chars().any(char::is_uppercase) {
            errors.push(FieldErrorCode::PasswordMissingUppercase);
        }
        if !password.chars().any(char::is_lowercase) {
            errors.push(FieldErrorCode::PasswordMissingLowercase);
        }
        if !password.chars().any(char::is_numeric) {
            errors.push(FieldErrorCode::PasswordMissingDigit);
        }
        if !password
            .chars()
            .any(|c| !c.is_alphanumeric() && !c.is_whitespace())
        {
            errors.push(FieldErrorCode::PasswordMissingSpecial);
        }

        if errors.is_empty() {
            Ok(Password(password))
        } else {
            Err(errors)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::validation::FieldErrorCode::{
        PasswordLength, PasswordMissingDigit, PasswordMissingLowercase, PasswordMissingSpecial,
        PasswordMissingUppercase,
    };

    #[test]
    fn password_is_nfc_normalized_but_not_trimmed() {
        let password = Password::parse(" Đa\u{300} Lạt 2026! ").unwrap();

        assert_eq!(password.as_str(), " Đà Lạt 2026! ");
    }

    #[test]
    fn password_debug_output_hides_the_password() {
        let password = Password::parse("Dalat@2026").unwrap();

        assert_eq!(format!("{password:?}"), "Password(..)");
    }

    #[test]
    fn password_must_have_8_to_128_characters() {
        assert!(Password::parse("Dl@t1234").is_ok());
        assert!(Password::parse(&format!("Dl@t1{}", "a".repeat(123))).is_ok());
        assert_eq!(
            Password::parse("Dl@t123").unwrap_err(),
            vec![PasswordLength]
        );
        assert_eq!(
            Password::parse(&format!("Dl@t1{}", "a".repeat(124))).unwrap_err(),
            vec![PasswordLength]
        );
    }

    #[test]
    fn password_length_counts_characters_after_nfc() {
        let decomposed = "Da\u{0323}lat@2026";

        let password = Password::parse(decomposed).unwrap();

        assert_eq!(password.as_str(), "Dạlat@2026");
        assert_eq!(password.as_str().chars().count(), 10);
    }

    #[test]
    fn password_accepts_vietnamese_letters() {
        assert!(Password::parse("Đà Lạt mùa đông 2026!").is_ok());
    }

    #[test]
    fn password_reports_every_missing_character_class() {
        assert_eq!(
            Password::parse("dalatmuadong").unwrap_err(),
            vec![
                PasswordMissingUppercase,
                PasswordMissingDigit,
                PasswordMissingSpecial
            ]
        );
        assert_eq!(
            Password::parse("DALAT@2026").unwrap_err(),
            vec![PasswordMissingLowercase]
        );
    }

    #[test]
    fn password_does_not_count_spaces_as_special_characters() {
        assert_eq!(
            Password::parse("Da lat 2026").unwrap_err(),
            vec![PasswordMissingSpecial]
        );
    }
}
