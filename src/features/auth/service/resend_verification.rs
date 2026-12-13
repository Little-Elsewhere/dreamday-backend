use chrono::{DateTime, Utc};

use crate::app::AppState;
use crate::features::auth::error::AuthError;
use crate::features::auth::model::{EmailAddress, TokenPurpose};
use crate::features::auth::service::email_token::{
    lock_user_by_email, send_token_email, spawn_token_email,
};
use crate::shared::locale::Locale;

pub(crate) fn resend_verification(state: &AppState, email: EmailAddress, locale: Locale) {
    let now = state.clock.now();
    let task_state = state.clone();
    spawn_token_email(state, async move {
        send_verification_link(&task_state, &email, locale, now).await
    });
}

async fn send_verification_link(
    state: &AppState,
    email: &EmailAddress,
    locale: Locale,
    now: DateTime<Utc>,
) -> Result<(), AuthError> {
    let (tx, user) = lock_user_by_email(state, email).await?;
    let Some(user) = user.filter(|user| user.email_verified_at.is_none()) else {
        return Ok(());
    };
    send_token_email(
        state,
        tx,
        user.id,
        email,
        TokenPurpose::VerifyEmail,
        locale,
        now,
    )
    .await
}
