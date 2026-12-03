#[derive(Clone, Copy)]
pub enum TokenPurpose {
    VerifyEmail,
}

impl TokenPurpose {
    pub fn as_str(self) -> &'static str {
        match self {
            TokenPurpose::VerifyEmail => "verify_email",
        }
    }
}
