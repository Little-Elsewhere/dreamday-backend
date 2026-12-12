use crate::app::AppState;
use crate::features::auth::error::AuthError;
use crate::features::auth::model::{EmailAddress, TokenPurpose};
use crate::features::auth::service::email_token::{lock_user_by_email, send_token_email};
use crate::shared::locale::Locale;

pub(crate) async fn resend_verification(
    state: &AppState,
    email: EmailAddress,
    locale: Locale,
) -> Result<(), AuthError> {
    let (tx, user) = lock_user_by_email(state, &email).await?;
    let Some(user) = user.filter(|user| user.email_verified_at.is_none()) else {
        return Ok(());
    };
    send_token_email(
        state,
        tx,
        user.id,
        &email,
        TokenPurpose::VerifyEmail,
        locale,
    )
    .await
}
