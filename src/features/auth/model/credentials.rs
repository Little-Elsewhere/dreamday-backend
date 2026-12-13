use std::fmt;

use unicode_normalization::UnicodeNormalization;

use crate::features::auth::constants::{MAX_LOGIN_PASSWORD_BYTES, PASSWORD_LENGTH};
use crate::features::auth::error::AuthError;
use crate::features::auth::model::EmailAddress;

pub(crate) fn normalize_entered_password(password: &str) -> Option<String> {
    if password.len() > MAX_LOGIN_PASSWORD_BYTES {
        return None;
    }
    let password: String = password.nfc().collect();
    (password.chars().count() <= *PASSWORD_LENGTH.end()).then_some(password)
}

pub(crate) struct Credentials {
    pub(crate) email: EmailAddress,
    pub(crate) password: String,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Credentials")
            .field("email", &self.email)
            .finish_non_exhaustive()
    }
}

impl Credentials {
    pub(crate) fn new(email: EmailAddress, password: &str) -> Result<Credentials, AuthError> {
        let password = normalize_entered_password(password).ok_or(AuthError::InvalidCredentials)?;
        Ok(Credentials { email, password })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credentials_normalize_the_password_to_nfc() {
        let email = EmailAddress::parse("an@example.com").unwrap();

        let credentials = Credentials::new(email, "Đa\u{300} La\u{323}t").unwrap();

        assert_eq!(credentials.password, "Đà Lạt");
    }

    #[test]
    fn credentials_keep_a_password_that_breaks_the_registration_rules() {
        let email = EmailAddress::parse("an@example.com").unwrap();

        let credentials = Credentials::new(email, "short").unwrap();

        assert_eq!(credentials.password, "short");
    }

    #[test]
    fn credentials_debug_hides_the_password() {
        let email = EmailAddress::parse("an@example.com").unwrap();

        let credentials = Credentials::new(email, "Dalat@2026").unwrap();

        assert!(!format!("{credentials:?}").contains("Dalat@2026"));
    }

    #[test]
    fn user_auth_s64_credentials_keep_128_decomposed_vietnamese_characters() {
        let email = EmailAddress::parse("an@example.com").unwrap();
        let decomposed = "e\u{323}\u{302}".repeat(128);

        let credentials = Credentials::new(email, &decomposed).unwrap();

        assert_eq!(credentials.password, "ệ".repeat(128));
    }

    #[test]
    fn user_auth_s64_credentials_refuse_129_characters() {
        let email = EmailAddress::parse("an@example.com").unwrap();

        let result = Credentials::new(email, &"a".repeat(129));

        assert!(matches!(result, Err(AuthError::InvalidCredentials)));
    }

    #[test]
    fn user_auth_s64_credentials_refuse_a_password_over_2048_bytes() {
        let email = EmailAddress::parse("an@example.com").unwrap();

        let result = Credentials::new(email, &"\u{302}".repeat(1025));

        assert!(matches!(result, Err(AuthError::InvalidCredentials)));
    }
}
