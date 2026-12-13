#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ReturnPath(String);

const MAX_RETURN_PATH_BYTES: usize = 2048;

impl ReturnPath {
    pub(crate) fn parse(value: &str) -> Option<ReturnPath> {
        let mut chars = value.chars();
        let internal = chars.next() == Some('/') && !matches!(chars.next(), Some('/' | '\\'));
        (internal && value.len() <= MAX_RETURN_PATH_BYTES).then(|| ReturnPath(value.to_string()))
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_auth_s44_a_path_outside_the_app_is_not_a_return_path() {
        for value in [
            "",
            "trips",
            "https://evil.example",
            "//evil.example",
            "/\\evil.example",
            &format!("/{}", "a".repeat(2048)),
        ] {
            assert_eq!(ReturnPath::parse(value), None, "{value}");
        }
    }

    #[test]
    fn a_path_inside_the_app_is_kept_with_its_query() {
        let path = ReturnPath::parse("/trips/abc?from=email").unwrap();

        assert_eq!(path.as_str(), "/trips/abc?from=email");
        assert!(ReturnPath::parse("/").is_some());
    }
}
