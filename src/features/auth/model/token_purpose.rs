#[derive(Clone, Copy)]
pub(crate) enum TokenPurpose {
    VerifyEmail,
}

impl TokenPurpose {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            TokenPurpose::VerifyEmail => "verify_email",
        }
    }
}
