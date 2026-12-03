use std::collections::BTreeMap;

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldErrorCode {
    EmailInvalid,
    DisplayNameLength,
    PasswordLength,
    PasswordMissingUppercase,
    PasswordMissingLowercase,
    PasswordMissingDigit,
    PasswordMissingSpecial,
}

pub type FieldErrors = BTreeMap<&'static str, Vec<FieldErrorCode>>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_error_codes_serialize_as_snake_case_strings() {
        let codes = vec![
            FieldErrorCode::EmailInvalid,
            FieldErrorCode::DisplayNameLength,
            FieldErrorCode::PasswordLength,
            FieldErrorCode::PasswordMissingUppercase,
            FieldErrorCode::PasswordMissingLowercase,
            FieldErrorCode::PasswordMissingDigit,
            FieldErrorCode::PasswordMissingSpecial,
        ];

        assert_eq!(
            serde_json::to_value(codes).unwrap(),
            serde_json::json!([
                "email_invalid",
                "display_name_length",
                "password_length",
                "password_missing_uppercase",
                "password_missing_lowercase",
                "password_missing_digit",
                "password_missing_special",
            ])
        );
    }
}
