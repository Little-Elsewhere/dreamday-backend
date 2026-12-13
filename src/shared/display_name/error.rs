#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::IntoStaticStr)]
#[strum(serialize_all = "snake_case")]
pub(crate) enum DisplayNameError {
    DisplayNameLength,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_error_code_is_a_snake_case_string() {
        let code: &'static str = DisplayNameError::DisplayNameLength.into();

        assert_eq!(code, "display_name_length");
    }
}
