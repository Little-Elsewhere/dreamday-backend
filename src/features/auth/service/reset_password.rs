use crate::app::AppState;
use crate::features::auth::db::{login_throttles, sessions, users};
use crate::features::auth::error::AuthError;
use crate::features::auth::model::{PasswordReset, TokenPurpose};
use crate::features::auth::security::password_hash::hash_password;
use crate::features::auth::service::email_token::{check_email_token, redeem_email_token};

pub(crate) async fn reset_password(
    state: &AppState,
    password_reset: PasswordReset,
) -> Result<(), AuthError> {
    let PasswordReset { token, password } = password_reset;
    let now = state.clock.now();
    let mut conn = state.db.acquire().await?;
    check_email_token(&mut conn, &token, TokenPurpose::ResetPassword, now).await?;
    drop(conn);
    let password_hash = hash_password(&state.cpu_limiter, password).await?;

    let mut tx = state.db.begin().await?;
    let user_id = redeem_email_token(&mut tx, &token, TokenPurpose::ResetPassword, now).await?;
    let email_hmac =
        users::update_user_password_after_reset(&mut tx, user_id, &password_hash, now).await?;
    sessions::revoke_user_sessions(&mut tx, user_id, now).await?;
    login_throttles::reset_login_throttle(&mut tx, &email_hmac, now).await?;
    tx.commit().await?;
    Ok(())
}
