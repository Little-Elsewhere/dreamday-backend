use askama::Template;

use crate::features::auth::error::AuthError;
use crate::features::auth::model::EmailAddress;
use crate::infra::mailer::Email;
use crate::shared::locale::Locale;

#[derive(Template)]
#[template(path = "email/account_exists.txt")]
struct AccountExistsTemplate<'a> {
    vi: bool,
    login_link: &'a str,
    reset_link: &'a str,
}

pub(crate) fn render_account_exists_email(
    app_url: &str,
    to: &EmailAddress,
    locale: Locale,
) -> Result<Email, AuthError> {
    let base = format!("{app_url}/{}", locale.code());
    let body = AccountExistsTemplate {
        vi: locale == Locale::Vi,
        login_link: &format!("{base}/login"),
        reset_link: &format!("{base}/forgot-password"),
    }
    .render()?;
    let subject = match locale {
        Locale::Vi => "Bạn đã có tài khoản Dreamday",
        Locale::En => "You already have a Dreamday account",
    };
    Ok(Email {
        to: to.as_str().to_string(),
        subject: subject.to_string(),
        body,
    })
}
