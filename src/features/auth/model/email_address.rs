use crate::features::auth::error::AuthFieldError;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct EmailAddress(String);

impl EmailAddress {
    pub(crate) fn parse(value: &str) -> Result<EmailAddress, Vec<AuthFieldError>> {
        let email = value.trim().to_lowercase();
        match email.parse::<lettre::Address>() {
            Ok(address)
                if address.domain().contains('.')
                    && !address.domain().starts_with('[')
                    && !address.user().starts_with('"') =>
            {
                Ok(EmailAddress(email))
            }
            _ => Err(vec![AuthFieldError::EmailInvalid]),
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
                vec![AuthFieldError::EmailInvalid],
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
    fn user_auth_s65_s66_email_rejects_ip_domains_and_quoted_names() {
        for email in [
            "an@[10.0.0.1]",
            "an@[IPv6:::1]",
            "\"an\"@example.com",
            "\"an nguyen\"@example.com",
        ] {
            assert_eq!(
                EmailAddress::parse(email),
                Err(vec![AuthFieldError::EmailInvalid]),
                "{email}"
            );
        }
    }
}
