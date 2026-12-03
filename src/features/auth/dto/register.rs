use serde::Deserialize;

use crate::features::auth::model::{DisplayName, EmailAddress, Password, Registration};
use crate::http::validation::FieldErrors;

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub display_name: String,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::validation::FieldErrorCode::{
        DisplayNameLength, EmailInvalid, PasswordLength, PasswordMissingDigit,
        PasswordMissingSpecial, PasswordMissingUppercase,
    };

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
