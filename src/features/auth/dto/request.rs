use serde::Deserialize;

use crate::features::auth::error::AuthFieldError;
use crate::features::auth::model::{
    Credentials, EmailAddress, Password, PasswordChange, PasswordReset, Registration, ReturnPath,
    normalize_entered_password,
};
use crate::http::error::AppError;
use crate::http::validation::FieldErrors;
use crate::shared::display_name::DisplayName;

#[derive(Deserialize)]
pub(crate) struct RegisterRequest {
    pub(crate) email: String,
    pub(crate) password: String,
    pub(crate) display_name: String,
    #[serde(default)]
    pub(crate) next: Option<String>,
}

impl TryFrom<RegisterRequest> for Registration {
    type Error = FieldErrors;

    fn try_from(request: RegisterRequest) -> Result<Registration, FieldErrors> {
        let email = EmailAddress::parse(&request.email);
        let password = Password::parse(&request.password);
        let display_name = DisplayName::parse(&request.display_name);
        let next = request.next.as_deref().and_then(ReturnPath::parse);

        match (email, password, display_name) {
            (Ok(email), Ok(password), Ok(display_name)) => Ok(Registration {
                email,
                password,
                display_name,
                next,
            }),
            (email, password, display_name) => {
                let mut errors = FieldErrors::default();
                if let Err(codes) = email {
                    errors.add("email", codes);
                }
                if let Err(codes) = password {
                    errors.add("password", codes);
                }
                if let Err(codes) = display_name {
                    errors.add("display_name", codes);
                }
                Err(errors)
            }
        }
    }
}

#[derive(Deserialize)]
pub(crate) struct VerifyEmailRequest {
    pub(crate) token: String,
}

#[derive(Deserialize)]
pub(crate) struct EmailRequest {
    pub(crate) email: String,
}

impl TryFrom<EmailRequest> for EmailAddress {
    type Error = FieldErrors;

    fn try_from(request: EmailRequest) -> Result<EmailAddress, FieldErrors> {
        EmailAddress::parse(&request.email).map_err(|codes| FieldErrors::single("email", codes))
    }
}

#[derive(Deserialize)]
pub(crate) struct LoginRequest {
    pub(crate) email: String,
    pub(crate) password: String,
}

impl TryFrom<LoginRequest> for Credentials {
    type Error = AppError;

    fn try_from(request: LoginRequest) -> Result<Credentials, AppError> {
        let email = EmailAddress::parse(&request.email)
            .map_err(|codes| FieldErrors::single("email", codes))?;
        Ok(Credentials::new(email, &request.password)?)
    }
}

#[derive(Deserialize)]
pub(crate) struct ChangePasswordRequest {
    pub(crate) current_password: String,
    pub(crate) new_password: String,
}

impl TryFrom<ChangePasswordRequest> for PasswordChange {
    type Error = FieldErrors;

    fn try_from(request: ChangePasswordRequest) -> Result<PasswordChange, FieldErrors> {
        let current_password = normalize_entered_password(&request.current_password);
        let new_password = Password::parse(&request.new_password);
        match (current_password, new_password) {
            (Some(current_password), Ok(new_password)) => Ok(PasswordChange {
                current_password,
                new_password,
            }),
            (current_password, new_password) => {
                let mut errors = FieldErrors::default();
                if current_password.is_none() {
                    errors.add("current_password", [AuthFieldError::PasswordIncorrect]);
                }
                if let Err(codes) = new_password {
                    errors.add("new_password", codes);
                }
                Err(errors)
            }
        }
    }
}

#[derive(Deserialize)]
pub(crate) struct ResetPasswordRequest {
    pub(crate) token: String,
    pub(crate) password: String,
}

impl TryFrom<ResetPasswordRequest> for PasswordReset {
    type Error = FieldErrors;

    fn try_from(request: ResetPasswordRequest) -> Result<PasswordReset, FieldErrors> {
        let password = Password::parse(&request.password)
            .map_err(|codes| FieldErrors::single("password", codes))?;
        Ok(PasswordReset {
            token: request.token,
            password,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_reports_errors_of_every_field_at_once() {
        let request = RegisterRequest {
            email: "an@".to_string(),
            password: "dalat".to_string(),
            display_name: " ".to_string(),
            next: None,
        };

        let errors = Registration::try_from(request).unwrap_err();

        assert_eq!(
            serde_json::to_value(errors).unwrap(),
            serde_json::json!({
                "email": ["email_invalid"],
                "display_name": ["display_name_length"],
                "password": [
                    "password_length",
                    "password_missing_uppercase",
                    "password_missing_digit",
                    "password_missing_special",
                ],
            })
        );
    }

    #[test]
    fn registration_keeps_the_parsed_values() {
        let request = RegisterRequest {
            email: "An@Example.com".to_string(),
            password: "Dalat@2026".to_string(),
            display_name: " An ".to_string(),
            next: None,
        };

        let registration = Registration::try_from(request).unwrap();

        assert_eq!(registration.email.as_str(), "an@example.com");
        assert_eq!(registration.password.as_str(), "Dalat@2026");
        assert_eq!(registration.display_name.as_str(), "An");
    }

    #[test]
    fn an_overlong_current_password_is_incorrect_without_hashing() {
        let request = ChangePasswordRequest {
            current_password: "a".repeat(129),
            new_password: "Moi@2026dalat".to_string(),
        };

        let errors = PasswordChange::try_from(request).unwrap_err();

        assert_eq!(
            serde_json::to_value(errors).unwrap(),
            serde_json::json!({ "current_password": ["password_incorrect"] })
        );
    }
}
