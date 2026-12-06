use serde::Deserialize;

use crate::features::auth::model::EmailAddress;
use crate::http::validation::FieldErrors;

#[derive(Deserialize)]
pub(crate) struct ResendVerificationRequest {
    pub(crate) email: String,
}

impl TryFrom<ResendVerificationRequest> for EmailAddress {
    type Error = FieldErrors;

    fn try_from(request: ResendVerificationRequest) -> Result<EmailAddress, FieldErrors> {
        EmailAddress::parse(&request.email).map_err(|codes| {
            let mut errors = FieldErrors::default();
            errors.add("email", codes);
            errors
        })
    }
}
