use axum::http::HeaderMap;
use axum::http::header::ACCEPT_LANGUAGE;
use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct RegisteredUser {
    pub id: Uuid,
    pub email_verified_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Copy)]
pub enum TokenPurpose {
    VerifyEmail,
}

impl TokenPurpose {
    pub fn as_str(self) -> &'static str {
        match self {
            TokenPurpose::VerifyEmail => "verify_email",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Locale {
    Vi,
    En,
}

impl Locale {
    pub fn from_headers(headers: &HeaderMap) -> Locale {
        let language = headers
            .get(ACCEPT_LANGUAGE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("");
        if language.trim_start().to_ascii_lowercase().starts_with("vi") {
            Locale::Vi
        } else {
            Locale::En
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Locale::Vi => "vi",
            Locale::En => "en",
        }
    }
}
