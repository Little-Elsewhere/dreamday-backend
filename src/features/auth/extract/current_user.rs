use axum::extract::FromRequestParts;
use axum::http::HeaderMap;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use uuid::Uuid;

use crate::app::AppState;
use crate::features::auth::error::AuthError;
use crate::features::auth::service;
use crate::http::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CurrentUser {
    pub(crate) session_id: Uuid,
    pub(crate) user_id: Uuid,
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<CurrentUser, AppError> {
        let token = bearer_token(&parts.headers).ok_or(AuthError::Unauthenticated)?;
        Ok(service::authenticate(state, token).await?)
    }
}

fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    let value = headers.get(AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = value.split_once(' ')?;
    let token = token.trim();
    (scheme.eq_ignore_ascii_case("Bearer") && !token.is_empty()).then_some(token)
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    fn headers_with(authorization: &'static str) -> HeaderMap {
        HeaderMap::from_iter([(AUTHORIZATION, HeaderValue::from_static(authorization))])
    }

    #[test]
    fn a_bearer_header_gives_its_token() {
        assert_eq!(bearer_token(&headers_with("Bearer abc")), Some("abc"));
    }

    #[test]
    fn the_scheme_is_case_insensitive() {
        assert_eq!(bearer_token(&headers_with("bearer abc")), Some("abc"));
    }

    #[test]
    fn a_header_without_a_bearer_token_gives_nothing() {
        for authorization in [
            "",
            "Bearer",
            "Bearer ",
            "Bearer   ",
            "Basic abc",
            "Bearerabc",
        ] {
            assert_eq!(
                bearer_token(&headers_with(authorization)),
                None,
                "authorization {authorization:?}"
            );
        }
    }

    #[test]
    fn a_missing_header_gives_nothing() {
        assert_eq!(bearer_token(&HeaderMap::new()), None);
    }
}
