use std::fmt;

use crate::features::auth::model::Password;

pub(crate) struct PasswordChange {
    pub(crate) current_password: String,
    pub(crate) new_password: Password,
}

impl fmt::Debug for PasswordChange {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PasswordChange")
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_change_debug_hides_both_passwords() {
        let password_change = PasswordChange {
            current_password: "Dalat@2026".to_string(),
            new_password: Password::parse("Moi@2026dalat").unwrap(),
        };

        let output = format!("{password_change:?}");

        assert!(!output.contains("Dalat@2026"));
        assert!(!output.contains("Moi@2026dalat"));
    }
}
