use crate::app::AppState;
use crate::features::auth::constants::SESSION_LIFETIME;
use crate::features::auth::db::sessions;
use crate::features::auth::error::AuthError;
use crate::features::auth::extract::CurrentUser;
use crate::features::auth::security::token::hash_token;

pub(crate) async fn authenticate(state: &AppState, token: &str) -> Result<CurrentUser, AuthError> {
    let now = state.clock.now();
    let mut conn = state.db.acquire().await?;
    let session = sessions::update_active_session_use(
        &mut conn,
        &hash_token(token),
        now,
        now + SESSION_LIFETIME,
    )
    .await?
    .ok_or(AuthError::Unauthenticated)?;
    Ok(CurrentUser {
        session_id: session.id,
        user_id: session.user_id,
    })
}
