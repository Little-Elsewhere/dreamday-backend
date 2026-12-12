use serde::Deserialize;

use crate::features::auth::model::{Password, PasswordReset};
use crate::http::validation::FieldErrors;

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
