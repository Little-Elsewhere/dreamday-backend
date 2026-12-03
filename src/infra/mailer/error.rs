#[derive(Debug, thiserror::Error)]
#[error("email could not be sent: {0}")]
pub struct MailError(pub(crate) String);
