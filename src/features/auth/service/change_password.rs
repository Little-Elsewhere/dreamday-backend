use crate::app::AppState;
use crate::features::auth::db::{sessions, users};
use crate::features::auth::error::AuthError;
use crate::features::auth::extract::CurrentUser;
use crate::features::auth::model::PasswordChange;
use crate::features::auth::security::password_hash::{hash_password, verify_password};

pub(crate) async fn change_password(
    state: &AppState,
    current_user: CurrentUser,
    password_change: PasswordChange,
) -> Result<(), AuthError> {
    let PasswordChange {
        current_password,
        new_password,
    } = password_change;
    let CurrentUser {
        session_id,
        user_id,
    } = current_user;
    let now = state.clock.now();

    let mut conn = state.db.acquire().await?;
    let password_hash = users::find_user_password_hash(&mut conn, user_id).await?;
    drop(conn);
    let matches = verify_password(
        &state.cpu_limiter,
        current_password,
        Some(password_hash.clone()),
    )
    .await?;
    if !matches {
        return Err(AuthError::PasswordIncorrect);
    }
    let new_hash = hash_password(&state.cpu_limiter, new_password).await?;

    let mut tx = state.db.begin().await?;
    if users::lock_user_password_hash(&mut tx, user_id).await? != password_hash {
        return Err(AuthError::PasswordIncorrect);
    }
    users::update_user_password(&mut tx, user_id, &new_hash, now).await?;
    sessions::revoke_other_user_sessions(&mut tx, user_id, session_id, now).await?;
    tx.commit().await?;
    Ok(())
}
