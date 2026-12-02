use argon2::Argon2;
use argon2::password_hash::PasswordHasher;
use askama::Template;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::{DateTime, TimeDelta, Utc};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::auth::db;
use crate::auth::dto::RegisterRequest;
use crate::auth::model::{Locale, NewEmailToken, NewUser, Password, Registration, TokenPurpose};
use crate::shared::crypto;
use crate::shared::error::AppError;
use crate::shared::mailer::Email;
use crate::shared::state::AppState;

const EMAIL_TOKEN_LIFETIME: TimeDelta = TimeDelta::minutes(15);

enum RegistrationNotice {
    VerifyEmail { token: String },
    AccountExists,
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
    let registration = Registration::try_from(request)?;
    let password_hash = hash_password(registration.password).await?;
    let email_hmac = crypto::hmac(&state.config.data_hmac_key, registration.email.as_str());

    let now = state.clock.now();
    let new_user = NewUser {
        email_ciphertext: crypto::encrypt(
            &state.config.data_encryption_key,
            registration.email.as_str(),
        ),
        email_hmac,
        password_hash,
        display_name_ciphertext: crypto::encrypt(
            &state.config.data_encryption_key,
            registration.display_name.as_str(),
        ),
        created_at: now,
    };

    let mut tx = state.db.begin().await?;
    let notice = match db::insert_user_unless_email_exists(&mut tx, &new_user).await? {
        Some(user_id) => RegistrationNotice::VerifyEmail {
            token: issue_verification_token(&mut tx, user_id, now).await?,
        },
        None => {
            let existing = db::get_user_by_email_hmac(&mut tx, &new_user.email_hmac).await?;
            if existing.email_verified_at.is_some() {
                RegistrationNotice::AccountExists
            } else {
                RegistrationNotice::VerifyEmail {
                    token: issue_verification_token(&mut tx, existing.id, now).await?,
                }
            }
        }
    };
    tx.commit().await?;

    match notice {
        RegistrationNotice::VerifyEmail { token } => {
            send_verification(state, registration.email.as_str(), &token, locale)
        }
        RegistrationNotice::AccountExists => {
            send_account_exists(state, registration.email.as_str(), locale)
        }
    }
}

async fn issue_verification_token(
    conn: &mut PgConnection,
    user_id: Uuid,
    now: DateTime<Utc>,
) -> Result<String, sqlx::Error> {
    let (token, token_hash) = new_token();
    let email_token = NewEmailToken {
        user_id,
        purpose: TokenPurpose::VerifyEmail,
        token_hash,
        created_at: now,
        expires_at: now + EMAIL_TOKEN_LIFETIME,
    };
    db::insert_email_token(conn, &email_token).await?;
    Ok(token)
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

fn send_verification(
    state: &AppState,
    email: &str,
    token: &str,
    locale: Locale,
) -> Result<(), AppError> {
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
