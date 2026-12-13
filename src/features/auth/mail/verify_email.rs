use askama::Template;

use crate::features::auth::constants::EMAIL_TOKEN_LIFETIME;
use crate::features::auth::error::AuthError;
use crate::features::auth::model::{EmailAddress, ReturnPath};
use crate::infra::mailer::Email;
use crate::shared::locale::Locale;

#[derive(Template)]
#[template(path = "email/verify_email.txt")]
struct VerifyEmailTemplate<'a> {
    vi: bool,
    link: &'a str,
    lifetime_minutes: i64,
}

pub(crate) fn render_verification_email(
    app_url: &str,
    to: &EmailAddress,
    token: &str,
    next: Option<&ReturnPath>,
    locale: Locale,
) -> Result<Email, AuthError> {
    let mut link = format!("{app_url}/{}/verify-email?token={token}", locale.code());
    if let Some(next) = next {
        link.push_str("&next=");
        link.extend(form_urlencoded::byte_serialize(next.as_str().as_bytes()));
    }
    let body = VerifyEmailTemplate {
        vi: locale == Locale::Vi,
        link: &link,
        lifetime_minutes: EMAIL_TOKEN_LIFETIME.num_minutes(),
    }
    .render()?;
    let subject = match locale {
        Locale::Vi => "Xác thực email Dreamday",
        Locale::En => "Verify your Dreamday email",
    };
    Ok(Email {
        to: to.as_str().to_string(),
        subject: subject.to_string(),
        body,
    })
}
