use crate::features::auth::model::{DisplayName, EmailAddress, Password};

#[derive(Debug)]
pub(crate) struct Registration {
    pub(crate) email: EmailAddress,
    pub(crate) password: Password,
    pub(crate) display_name: DisplayName,
}
