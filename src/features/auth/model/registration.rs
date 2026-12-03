use crate::features::auth::model::{DisplayName, EmailAddress, Password};

#[derive(Debug)]
pub struct Registration {
    pub email: EmailAddress,
    pub password: Password,
    pub display_name: DisplayName,
}
