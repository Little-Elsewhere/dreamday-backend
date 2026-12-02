use askama::Template;

use crate::auth::model::EmailAddress;
use crate::shared::error::AppError;
use crate::shared::locale::Locale;
use crate::shared::mailer::Email;
use crate::shared::state::AppState;

#[derive(Template)]
#[template(path = "email/verify_email.txt")]
struct VerifyEmailTemplate<'a> {
    vi: bool,
    link: &'a str,
}

#[derive(Template)]
#[template(path = "email/account_exists.txt")]
struct AccountExistsTemplate<'a> {
    vi: bool,
    login_link: &'a str,
    reset_link: &'a str,
}

pub fn render_verification_email(
    app_url: &str,
    to: &EmailAddress,
    token: &str,
    locale: Locale,
) -> Result<Email, AppError> {
    let link = format!("{app_url}/{}/verify-email?token={token}", locale.code());
    let body = VerifyEmailTemplate {
        vi: locale == Locale::Vi,
        link: &link,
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

pub fn render_account_exists_email(
    app_url: &str,
    to: &EmailAddress,
    locale: Locale,
) -> Result<Email, AppError> {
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

pub fn send_in_background(state: &AppState, email: Email) {
    let mailer = state.mailer.clone();
    state.background_tasks.spawn(async move {
        if let Err(error) = mailer.send(&email).await {
            tracing::error!(%error, "email was not sent");
        }
    });
}
