use crate::app::AppState;
use crate::features::auth::db::sessions;
use crate::features::auth::error::AuthError;
use crate::features::auth::extract::CurrentUser;

pub(crate) async fn logout(state: &AppState, current_user: CurrentUser) -> Result<(), AuthError> {
    let mut conn = state.db.acquire().await?;
    sessions::revoke_session(&mut conn, current_user.session_id, state.clock.now()).await?;
    Ok(())
}
