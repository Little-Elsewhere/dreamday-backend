use crate::features::auth::model::{EmailAddress, Password, ReturnPath};
use crate::shared::display_name::DisplayName;

#[derive(Debug)]
pub(crate) struct Registration {
    pub(crate) email: EmailAddress,
    pub(crate) password: Password,
    pub(crate) display_name: DisplayName,
    pub(crate) next: Option<ReturnPath>,
}
