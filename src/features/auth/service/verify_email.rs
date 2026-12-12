use crate::app::AppState;
use crate::features::auth::db::users;
use crate::features::auth::error::AuthError;
use crate::features::auth::model::TokenPurpose;
use crate::features::auth::service::email_token::redeem_email_token;

pub(crate) async fn verify_email(state: &AppState, token: &str) -> Result<(), AuthError> {
    let now = state.clock.now();

    let mut tx = state.db.begin().await?;
    let user_id = redeem_email_token(&mut tx, token, TokenPurpose::VerifyEmail, now).await?;
    users::update_user_email_verified_at(&mut tx, user_id, now).await?;
    tx.commit().await?;
    Ok(())
}
