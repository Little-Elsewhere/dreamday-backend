use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct VerifyEmailRequest {
    pub(crate) token: String,
}
