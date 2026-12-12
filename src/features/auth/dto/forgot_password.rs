use serde::Deserialize;

use crate::features::auth::model::EmailAddress;
use crate::http::validation::FieldErrors;

#[derive(Deserialize)]
pub(crate) struct ForgotPasswordRequest {
    pub(crate) email: String,
}

impl TryFrom<ForgotPasswordRequest> for EmailAddress {
    type Error = FieldErrors;

    fn try_from(request: ForgotPasswordRequest) -> Result<EmailAddress, FieldErrors> {
        EmailAddress::parse(&request.email).map_err(|codes| FieldErrors::single("email", codes))
    }
}
