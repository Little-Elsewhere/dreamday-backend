use std::fmt;
use std::ops::RangeInclusive;

use chrono::{DateTime, Utc};
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;

use crate::features::auth::dto::RegisterRequest;
use crate::http::validation::{FieldErrorCode, FieldErrors};

const DISPLAY_NAME_LENGTH: RangeInclusive<usize> = 1..=50;
const PASSWORD_LENGTH: RangeInclusive<usize> = 8..=128;

#[derive(Debug, Clone, PartialEq)]
pub struct EmailAddress(String);

impl EmailAddress {
    pub fn parse(value: &str) -> Result<EmailAddress, Vec<FieldErrorCode>> {
        let email = value.trim().to_lowercase();
        match email.parse::<lettre::Address>() {
            Ok(address) if address.domain().contains('.') => Ok(EmailAddress(email)),
            _ => Err(vec![FieldErrorCode::EmailInvalid]),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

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

#[derive(Debug)]
pub struct Registration {
    pub email: EmailAddress,
    pub password: Password,
    pub display_name: DisplayName,
}

impl TryFrom<RegisterRequest> for Registration {
    type Error = FieldErrors;

    fn try_from(request: RegisterRequest) -> Result<Registration, FieldErrors> {
        let email = EmailAddress::parse(&request.email);
        let password = Password::parse(&request.password);
        let display_name = DisplayName::parse(&request.display_name);

        match (email, password, display_name) {
            (Ok(email), Ok(password), Ok(display_name)) => Ok(Registration {
                email,
                password,
                display_name,
            }),
            (email, password, display_name) => {
                let mut errors = FieldErrors::new();
                if let Err(codes) = email {
                    errors.insert("email", codes);
                }
                if let Err(codes) = password {
                    errors.insert("password", codes);
                }
                if let Err(codes) = display_name {
                    errors.insert("display_name", codes);
                }
                Err(errors)
            }
        }
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::validation::FieldErrorCode::{
        DisplayNameLength, EmailInvalid, PasswordLength, PasswordMissingDigit,
        PasswordMissingLowercase, PasswordMissingSpecial, PasswordMissingUppercase,
    };

    #[test]
    fn email_is_trimmed_and_lowercased() {
        let email = EmailAddress::parse(" An@Example.COM ").unwrap();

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

    #[test]
    fn registration_reports_errors_of_every_field_at_once() {
        let request = RegisterRequest {
            email: "an@".to_string(),
            password: "dalat".to_string(),
            display_name: " ".to_string(),
        };

        let errors = Registration::try_from(request).unwrap_err();

        assert_eq!(errors["email"], vec![EmailInvalid]);
        assert_eq!(errors["display_name"], vec![DisplayNameLength]);
        assert_eq!(
            errors["password"],
            vec![
                PasswordLength,
                PasswordMissingUppercase,
                PasswordMissingDigit,
                PasswordMissingSpecial
            ]
        );
    }

    #[test]
    fn registration_keeps_the_parsed_values() {
        let request = RegisterRequest {
            email: "An@Example.com".to_string(),
            password: "Dalat@2026".to_string(),
            display_name: " An ".to_string(),
        };

        let registration = Registration::try_from(request).unwrap();

        assert_eq!(registration.email.as_str(), "an@example.com");
        assert_eq!(registration.password.as_str(), "Dalat@2026");
        assert_eq!(registration.display_name.as_str(), "An");
    }
}
