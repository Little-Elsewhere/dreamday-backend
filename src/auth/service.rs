use argon2::Argon2;
use argon2::password_hash::PasswordHasher;
use askama::Template;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::TimeDelta;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::auth::dto::RegisterRequest;
use crate::auth::model::{Locale, Password, RegisteredUser, Registration, TokenPurpose};
use crate::shared::crypto;
use crate::shared::error::AppError;
use crate::shared::mailer::Email;
use crate::shared::state::AppState;

const EMAIL_TOKEN_LIFETIME: TimeDelta = TimeDelta::minutes(15);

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

pub async fn register(
    state: &AppState,
    request: RegisterRequest,
    locale: Locale,
) -> Result<(), AppError> {
    let registration = Registration::try_from(request)?;
    let password_hash = hash_password(registration.password).await?;
    let email_hmac = crypto::hmac(&state.config.data_hmac_key, registration.email.as_str());

    let existing = sqlx::query_as!(
        RegisteredUser,
        "SELECT id, email_verified_at FROM users WHERE email_hmac = $1",
        email_hmac
    )
    .fetch_optional(&state.db)
    .await?;

    match existing {
        None => {
            let now = state.clock.now();
            let user_id = sqlx::query_scalar!(
                "INSERT INTO users (email_ciphertext, email_hmac, password_hash, display_name_ciphertext, created_at, updated_at)
                 VALUES ($1, $2, $3, $4, $5, $5)
                 RETURNING id",
                crypto::encrypt(&state.config.data_encryption_key, registration.email.as_str()),
                email_hmac,
                password_hash,
                crypto::encrypt(&state.config.data_encryption_key, registration.display_name.as_str()),
                now
            )
            .fetch_one(&state.db)
            .await?;
            send_verification(state, user_id, registration.email.as_str(), locale).await?;
        }
        Some(user) if user.email_verified_at.is_some() => {
            send_account_exists(state, registration.email.as_str(), locale)?;
        }
        Some(user) => {
            send_verification(state, user.id, registration.email.as_str(), locale).await?;
        }
    }

    Ok(())
}

async fn hash_password(password: Password) -> Result<String, AppError> {
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_str().as_bytes())
            .map(|hash| hash.to_string())
            .map_err(|error| AppError::Internal(error.to_string()))
    })
    .await
    .map_err(|error| AppError::Internal(error.to_string()))?
}

fn new_token() -> (String, Vec<u8>) {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("the operating system provides random bytes");
    let token = URL_SAFE_NO_PAD.encode(bytes);
    let hash = Sha256::digest(token.as_bytes()).to_vec();
    (token, hash)
}

async fn send_verification(
    state: &AppState,
    user_id: Uuid,
    email: &str,
    locale: Locale,
) -> Result<(), AppError> {
    let (token, token_hash) = new_token();
    let now = state.clock.now();
    sqlx::query!(
        "INSERT INTO email_tokens (user_id, purpose, token_hash, created_at, expires_at)
         VALUES ($1, $2, $3, $4, $5)",
        user_id,
        TokenPurpose::VerifyEmail.as_str(),
        token_hash,
        now,
        now + EMAIL_TOKEN_LIFETIME
    )
    .execute(&state.db)
    .await?;

    let link = format!(
        "{}/{}/verify-email?token={token}",
        state.config.app_url,
        locale.code()
    );
    let body = VerifyEmailTemplate {
        vi: locale == Locale::Vi,
        link: &link,
    }
    .render()
    .map_err(|error| AppError::Internal(error.to_string()))?;
    let subject = match locale {
        Locale::Vi => "Xác thực email Dreamday",
        Locale::En => "Verify your Dreamday email",
    };
    send_in_background(state, email, subject, body);
    Ok(())
}

fn send_account_exists(state: &AppState, email: &str, locale: Locale) -> Result<(), AppError> {
    let base = format!("{}/{}", state.config.app_url, locale.code());
    let body = AccountExistsTemplate {
        vi: locale == Locale::Vi,
        login_link: &format!("{base}/login"),
        reset_link: &format!("{base}/forgot-password"),
    }
    .render()
    .map_err(|error| AppError::Internal(error.to_string()))?;
    let subject = match locale {
        Locale::Vi => "Bạn đã có tài khoản Dreamday",
        Locale::En => "You already have a Dreamday account",
    };
    send_in_background(state, email, subject, body);
    Ok(())
}

fn send_in_background(state: &AppState, to: &str, subject: &str, body: String) {
    let mailer = state.mailer.clone();
    let email = Email {
        to: to.to_string(),
        subject: subject.to_string(),
        body,
    };
    tokio::task::spawn_blocking(move || {
        if let Err(error) = mailer.send(&email) {
            tracing::error!(%error, "email was not sent");
        }
    });
}
