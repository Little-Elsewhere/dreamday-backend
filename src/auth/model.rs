use std::ops::RangeInclusive;

use axum::http::HeaderMap;
use axum::http::header::ACCEPT_LANGUAGE;
use chrono::{DateTime, Utc};
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;

use crate::shared::error::FieldErrorCode;

pub struct NewUser {
    pub email_ciphertext: Vec<u8>,
    pub email_hmac: Vec<u8>,
    pub password_hash: String,
    pub display_name_ciphertext: Vec<u8>,
    pub created_at: DateTime<Utc>,
}

pub struct RegisteredUser {
    pub id: Uuid,
    pub email_verified_at: Option<DateTime<Utc>>,
}

pub struct NewEmailToken {
    pub user_id: Uuid,
    pub purpose: TokenPurpose,
    pub token_hash: Vec<u8>,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Clone, Copy)]
pub enum TokenPurpose {
    VerifyEmail,
}

impl TokenPurpose {
    pub fn as_str(self) -> &'static str {
        match self {
            TokenPurpose::VerifyEmail => "verify_email",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Locale {
    Vi,
    En,
}

impl Locale {
    pub fn from_headers(headers: &HeaderMap) -> Locale {
        let language = headers
            .get(ACCEPT_LANGUAGE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("");
        if language.trim_start().to_ascii_lowercase().starts_with("vi") {
            Locale::Vi
        } else {
            Locale::En
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Locale::Vi => "vi",
            Locale::En => "en",
        }
    }
}

const DISPLAY_NAME_LENGTH: RangeInclusive<usize> = 1..=50;
const PASSWORD_LENGTH: RangeInclusive<usize> = 8..=128;
const EMAIL_MAX_LENGTH: usize = 254;

#[derive(Debug, PartialEq)]
pub struct EmailAddress(String);

impl EmailAddress {
    pub fn parse(raw: &str) -> Result<EmailAddress, Vec<FieldErrorCode>> {
        let email = raw.trim().to_lowercase();
        if is_well_formed_email(&email) {
            Ok(EmailAddress(email))
        } else {
            Err(vec![FieldErrorCode::EmailInvalid])
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn is_well_formed_email(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !email.contains(char::is_whitespace)
        && email.len() <= EMAIL_MAX_LENGTH
}

pub struct Password(String);

impl Password {
    pub fn parse(raw: &str) -> Result<Password, Vec<FieldErrorCode>> {
        let password: String = raw.nfc().collect();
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
        if !password.chars().any(is_special_character) {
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

fn is_special_character(character: char) -> bool {
    !character.is_alphanumeric() && !character.is_whitespace()
}

#[derive(Debug, PartialEq)]
pub struct DisplayName(String);

impl DisplayName {
    pub fn parse(raw: &str) -> Result<DisplayName, Vec<FieldErrorCode>> {
        let display_name: String = raw.trim().nfc().collect();
        if DISPLAY_NAME_LENGTH.contains(&display_name.chars().count()) {
            Ok(DisplayName(display_name))
        } else {
            Err(vec![FieldErrorCode::DisplayNameLength])
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

pub struct Registration {
    pub email: EmailAddress,
    pub password: Password,
    pub display_name: DisplayName,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::error::FieldErrorCode::EmailInvalid;

    #[test]
    fn email_is_trimmed_and_lowercased() {
        let email = EmailAddress::parse(" An@Example.com ").unwrap();
        assert_eq!(email.as_str(), "an@example.com");
    }

    #[test]
    fn email_accepts_common_addresses() {
        for email in [
            "an@example.com",
            "an.nguyen@mail.example.vn",
            "an+trip@example.com",
            "an_nguyen-2026@sub.example.co",
        ] {
            assert!(EmailAddress::parse(email).is_ok(), "{email}");
        }
    }

    #[test]
    fn email_rejects_malformed_addresses() {
        for email in [
            "",
            "an@",
            "@example.com",
            "an",
            "an@example",
            "an@@example.com",
            "an@example..com",
            "an@.example.com",
            "an@example.com.",
            "an@-example.com",
            "an@example-.com",
            "an@exa mple.com",
            "an @example.com",
            "an..nguyen@example.com",
            ".an@example.com",
            "an.@example.com",
        ] {
            assert_eq!(
                EmailAddress::parse(email).unwrap_err(),
                vec![EmailInvalid],
                "{email}"
            );
        }
    }

    #[test]
    fn email_rejects_addresses_that_are_too_long() {
        let long_local = format!("{}@example.com", "a".repeat(65));
        let long_label = format!("an@{}.com", "a".repeat(64));
        let long_total = format!("an@{}.com", vec!["a".repeat(60); 5].join("."));

        for email in [long_local, long_label, long_total] {
            assert!(EmailAddress::parse(&email).is_err(), "{email}");
        }
    }

    #[test]
    fn email_without_a_domain_is_rejected() {
        assert_eq!(
            EmailAddress::parse("an@"),
            Err(vec![FieldErrorCode::EmailInvalid])
        );
    }

    #[test]
    fn password_reports_every_missing_rule() {
        assert_eq!(
            Password::parse("dalatmuadong").err(),
            Some(vec![
                FieldErrorCode::PasswordMissingUppercase,
                FieldErrorCode::PasswordMissingDigit,
                FieldErrorCode::PasswordMissingSpecial,
            ])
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
    fn vietnamese_password_is_accepted() {
        assert!(Password::parse("Đà Lạt mùa đông 2026!").is_ok());
    }

    #[test]
    fn display_name_is_trimmed() {
        let name = DisplayName::parse("  Bình Nguyễn  ").unwrap();
        assert_eq!(name.as_str(), "Bình Nguyễn");
    }

    #[test]
    fn display_name_of_only_spaces_is_rejected() {
        assert_eq!(
            DisplayName::parse("   "),
            Err(vec![FieldErrorCode::DisplayNameLength])
        );
    }
}
