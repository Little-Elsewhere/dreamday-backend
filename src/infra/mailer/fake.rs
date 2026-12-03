use std::sync::Mutex;

use async_trait::async_trait;

use crate::infra::mailer::{Email, MailError, Mailer};

#[derive(Default)]
pub struct FakeMailer {
    sent: Mutex<Vec<Email>>,
}

impl FakeMailer {
    pub fn sent(&self) -> Vec<Email> {
        self.sent.lock().unwrap().clone()
    }
}

#[async_trait]
impl Mailer for FakeMailer {
    async fn send(&self, email: &Email) -> Result<(), MailError> {
        self.sent.lock().unwrap().push(email.clone());
        Ok(())
    }
}
