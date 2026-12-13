use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct LoginResponse {
    pub(crate) token: String,
}
