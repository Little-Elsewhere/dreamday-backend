use std::fmt;

use crate::features::auth::model::Password;

pub(crate) struct PasswordReset {
    pub(crate) token: String,
    pub(crate) password: Password,
}

impl fmt::Debug for PasswordReset {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PasswordReset")
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_reset_debug_hides_the_token_and_the_password() {
        let password_reset = PasswordReset {
            token: "reset-token-value".to_string(),
            password: Password::parse("Dalat@2026").unwrap(),
        };

        let output = format!("{password_reset:?}");

        assert!(!output.contains("reset-token-value"));
        assert!(!output.contains("Dalat@2026"));
    }
}
