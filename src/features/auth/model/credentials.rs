use std::fmt;

use unicode_normalization::UnicodeNormalization;

use crate::features::auth::model::EmailAddress;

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
    pub(crate) fn new(email: EmailAddress, password: &str) -> Credentials {
        Credentials {
            email,
            password: password.nfc().collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credentials_normalize_the_password_to_nfc() {
        let email = EmailAddress::parse("an@example.com").unwrap();

        let credentials = Credentials::new(email, "Đa\u{300} La\u{323}t");

        assert_eq!(credentials.password, "Đà Lạt");
    }

    #[test]
    fn credentials_keep_a_password_that_breaks_the_registration_rules() {
        let email = EmailAddress::parse("an@example.com").unwrap();

        let credentials = Credentials::new(email, "short");

        assert_eq!(credentials.password, "short");
    }

    #[test]
    fn credentials_debug_hides_the_password() {
        let email = EmailAddress::parse("an@example.com").unwrap();

        let credentials = Credentials::new(email, "Dalat@2026");

        assert!(!format!("{credentials:?}").contains("Dalat@2026"));
    }
}
