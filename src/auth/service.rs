use argon2::Argon2;
use argon2::password_hash::PasswordHasher;
use askama::Template;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::TimeDelta;
use sha2::{Digest, Sha256};
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;

use crate::auth::dto::RegisterRequest;
use crate::auth::model::{Locale, RegisteredUser, TokenPurpose};
use crate::shared::crypto;
use crate::shared::error::{AppError, FieldErrors};
use crate::shared::mailer::Email;
use crate::shared::state::AppState;

const EMAIL_TOKEN_LIFETIME: TimeDelta = TimeDelta::minutes(15);
const DISPLAY_NAME_LENGTH: std::ops::RangeInclusive<usize> = 1..=50;
const PASSWORD_LENGTH: std::ops::RangeInclusive<usize> = 8..=128;

struct Registration {
    email: String,
    password: String,
    display_name: String,
}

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
    let registration = validate(request)?;
    let password_hash = hash_password(registration.password).await?;
    let email_hmac = crypto::hmac(&state.config.data_hmac_key, &registration.email);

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
                crypto::encrypt(&state.config.data_encryption_key, &registration.email),
                email_hmac,
                password_hash,
                crypto::encrypt(&state.config.data_encryption_key, &registration.display_name),
                now
            )
            .fetch_one(&state.db)
            .await?;
            send_verification(state, user_id, &registration.email, locale).await?;
        }
        Some(user) if user.email_verified_at.is_some() => {
            send_account_exists(state, &registration.email, locale)?;
        }
        Some(user) => {
            send_verification(state, user.id, &registration.email, locale).await?;
        }
    }

    Ok(())
}

fn validate(request: RegisterRequest) -> Result<Registration, AppError> {
    let email = request.email.trim().to_lowercase();
    let display_name: String = request.display_name.trim().nfc().collect();
    let password: String = request.password.nfc().collect();

    let mut errors = FieldErrors::new();
    if !is_valid_email(&email) {
        errors.insert("email", vec!["email_invalid"]);
    }
    if !DISPLAY_NAME_LENGTH.contains(&display_name.chars().count()) {
        errors.insert("display_name", vec!["display_name_length"]);
    }
    let password_errors = password_errors(&password);
    if !password_errors.is_empty() {
        errors.insert("password", password_errors);
    }

    if errors.is_empty() {
        Ok(Registration {
            email,
            password,
            display_name,
        })
    } else {
        Err(AppError::Validation(errors))
    }
}

fn is_valid_email(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !email.contains(char::is_whitespace)
        && email.len() <= 254
}

fn password_errors(password: &str) -> Vec<&'static str> {
    let mut errors = Vec::new();
    if !PASSWORD_LENGTH.contains(&password.chars().count()) {
        errors.push("password_length");
    }
    if !password.chars().any(char::is_uppercase) {
        errors.push("password_missing_uppercase");
    }
    if !password.chars().any(char::is_lowercase) {
        errors.push("password_missing_lowercase");
    }
    if !password.chars().any(char::is_numeric) {
        errors.push("password_missing_digit");
    }
    if !password
        .chars()
        .any(|c| !c.is_alphanumeric() && !c.is_whitespace())
    {
        errors.push("password_missing_special");
    }
    errors
}

async fn hash_password(password: String) -> Result<String, AppError> {
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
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
