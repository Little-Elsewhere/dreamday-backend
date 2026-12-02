use serde::Deserialize;

use crate::auth::model::{DisplayName, EmailAddress, Password, Registration};
use crate::shared::error::{AppError, FieldErrors};

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub display_name: String,
}

impl TryFrom<RegisterRequest> for Registration {
    type Error = AppError;

    fn try_from(request: RegisterRequest) -> Result<Registration, AppError> {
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
                Err(AppError::Validation(errors))
            }
        }
    }
}
