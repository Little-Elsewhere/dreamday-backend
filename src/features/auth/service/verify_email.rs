use crate::app::AppState;
use crate::features::auth::db::{email_tokens, users};
use crate::features::auth::error::AuthError;
use crate::features::auth::model::TokenPurpose;
use crate::features::auth::security::token::hash_token;

pub(crate) async fn verify_email(state: &AppState, token: &str) -> Result<(), AuthError> {
    let now = state.clock.now();
    let token_hash = hash_token(token);

    let mut tx = state.db.begin().await?;
    let email_token =
        email_tokens::lock_email_token_by_hash(&mut tx, &token_hash, TokenPurpose::VerifyEmail)
            .await?
            .filter(|email_token| {
                email_token.consumed_at.is_none() && email_token.revoked_at.is_none()
            })
            .ok_or(AuthError::TokenInvalid)?;
    if email_token.expires_at <= now {
        return Err(AuthError::TokenExpired);
    }
    email_tokens::consume_email_token(&mut tx, email_token.id, now).await?;
    users::update_user_email_verified_at(&mut tx, email_token.user_id, now).await?;
    tx.commit().await?;
    Ok(())
}
