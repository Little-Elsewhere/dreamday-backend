use crate::app::AppState;
use crate::features::auth::constants::EMAIL_TOKEN_COOLDOWN;
use crate::features::auth::db::users::{self, NewUser};
use crate::features::auth::error::AuthError;
use crate::features::auth::mail::account_exists::render_account_exists_email;
use crate::features::auth::mail::verify_email::render_verification_email;
use crate::features::auth::model::{Registration, TokenPurpose};
use crate::features::auth::security::password_hash::hash_password;
use crate::features::auth::service::email_token::{issue_email_token, reissue_email_token};
use crate::features::email_log::{EmailKind, record_email_unless_recent};
use crate::infra::mailer;
use crate::shared::crypto;
use crate::shared::locale::Locale;

pub(crate) async fn register(
    state: &AppState,
    registration: Registration,
    locale: Locale,
) -> Result<(), AuthError> {
    let Registration {
        email,
        password,
        display_name,
        next,
    } = registration;
    let key = &state.config.data_encryption_key;
    let now = state.clock.now();
    let new_user = NewUser {
        email_ciphertext: crypto::encrypt(key, email.as_str()),
        email_hmac: crypto::hmac(&state.config.data_hmac_key, email.as_str()),
        password_hash: hash_password(&state.cpu_limiter, password).await?,
        display_name_ciphertext: crypto::encrypt(key, display_name.as_str()),
        created_at: now,
    };
    let app_url = &state.config.app_url;

    let mut tx = state.db.begin().await?;
    let message = match users::insert_user_unless_email_exists(&mut tx, &new_user).await? {
        Some(user_id) => {
            let token = issue_email_token(&mut tx, user_id, TokenPurpose::VerifyEmail, now).await?;
            Some(render_verification_email(
                app_url,
                &email,
                &token,
                next.as_ref(),
                locale,
            )?)
        }
        None => {
            let existing = users::lock_user_by_email_hmac(&mut tx, &new_user.email_hmac)
                .await?
                .ok_or(sqlx::Error::RowNotFound)?;
            if existing.email_verified_at.is_some() {
                let should_send = record_email_unless_recent(
                    &mut tx,
                    &new_user.email_hmac,
                    EmailKind::AccountExists,
                    now,
                    EMAIL_TOKEN_COOLDOWN,
                )
                .await?;
                if should_send {
                    Some(render_account_exists_email(app_url, &email, locale)?)
                } else {
                    None
                }
            } else {
                match reissue_email_token(&mut tx, existing.id, TokenPurpose::VerifyEmail, now)
                    .await?
                {
                    Some(token) => Some(render_verification_email(
                        app_url,
                        &email,
                        &token,
                        next.as_ref(),
                        locale,
                    )?),
                    None => None,
                }
            }
        }
    };
    tx.commit().await?;

    if let Some(message) = message {
        mailer::send_in_background(&state.background_tasks, state.mailer.clone(), message);
    }
    Ok(())
}
