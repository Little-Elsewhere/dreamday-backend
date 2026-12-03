#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Locale {
    Vi,
    En,
}

impl Locale {
    pub(crate) fn from_accept_language(header: &str) -> Locale {
        let first_tag = header.split([',', ';']).next().unwrap_or("").trim();
        let language = first_tag.split('-').next().unwrap_or("");
        if language.eq_ignore_ascii_case("vi") {
            Locale::Vi
        } else {
            Locale::En
        }
    }

    pub(crate) fn code(self) -> &'static str {
        match self {
            Locale::Vi => "vi",
            Locale::En => "en",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_vietnamese_from_the_first_tag() {
        for header in ["vi", "VI", "vi-VN", "vi-VN,en;q=0.5", " vi ; q=1"] {
            assert_eq!(Locale::from_accept_language(header), Locale::Vi, "{header}");
        }
    }

    #[test]
    fn falls_back_to_english() {
        for header in ["", "en", "en-US,vi;q=0.9", "fr", "video"] {
            assert_eq!(Locale::from_accept_language(header), Locale::En, "{header}");
        }
    }
}
