use crate::app::AppState;
use crate::features::auth::db::users;
use crate::features::auth::error::AuthError;
use crate::features::auth::mail::verify_email::render_verification_email;
use crate::features::auth::model::EmailAddress;
use crate::features::auth::service::email_token::reissue_verification_token;
use crate::infra::mailer;
use crate::shared::crypto;
use crate::shared::locale::Locale;

pub(crate) async fn resend_verification(
    state: &AppState,
    email: EmailAddress,
    locale: Locale,
) -> Result<(), AuthError> {
    let now = state.clock.now();
    let email_hmac = crypto::hmac(&state.config.data_hmac_key, email.as_str());

    let mut tx = state.db.begin().await?;
    let Some(user) = users::lock_user_by_email_hmac(&mut tx, &email_hmac).await? else {
        return Ok(());
    };
    if user.email_verified_at.is_some() {
        return Ok(());
    }
    let Some(token) = reissue_verification_token(&mut tx, user.id, now).await? else {
        return Ok(());
    };
    let message = render_verification_email(&state.config.app_url, &email, &token, locale)?;
    tx.commit().await?;

    mailer::send_in_background(&state.background_tasks, state.mailer.clone(), message);
    Ok(())
}
