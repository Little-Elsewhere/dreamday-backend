mod error;
mod fake;
mod smtp;

use std::sync::Arc;

use async_trait::async_trait;
use tokio_util::task::TaskTracker;

pub use error::MailError;
pub use fake::FakeMailer;
pub(crate) use smtp::SmtpMailer;

#[derive(Debug, Clone, PartialEq)]
pub struct Email {
    pub to: String,
    pub subject: String,
    pub body: String,
}

#[async_trait]
pub trait Mailer: Send + Sync {
    async fn send(&self, email: &Email) -> Result<(), MailError>;
}

pub(crate) fn send_in_background(
    background_tasks: &TaskTracker,
    mailer: Arc<dyn Mailer>,
    email: Email,
) {
    background_tasks.spawn(async move {
        if let Err(error) = mailer.send(&email).await {
            tracing::error!(%error, "email was not sent");
        }
    });
}
