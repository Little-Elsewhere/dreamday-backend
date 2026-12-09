use serde::{Deserialize, Serialize};

use crate::features::auth::model::{Credentials, EmailAddress};
use crate::http::validation::FieldErrors;

#[derive(Deserialize)]
pub(crate) struct LoginRequest {
    pub(crate) email: String,
    pub(crate) password: String,
}

#[derive(Serialize)]
pub(crate) struct LoginResponse {
    pub(crate) token: String,
}

impl TryFrom<LoginRequest> for Credentials {
    type Error = FieldErrors;

    fn try_from(request: LoginRequest) -> Result<Credentials, FieldErrors> {
        let email = EmailAddress::parse(&request.email).map_err(|codes| {
            let mut errors = FieldErrors::default();
            errors.add("email", codes);
            errors
        })?;
        Ok(Credentials::new(email, &request.password))
    }
}
