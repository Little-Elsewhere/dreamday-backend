use uuid::Uuid;

use crate::app::AppState;
use crate::features::auth::db::users::{self, AccountRow};
use crate::features::auth::error::AuthError;
use crate::features::auth::model::Account;
use crate::shared::crypto;
use crate::shared::display_name::DisplayName;

pub(crate) async fn get_account(state: &AppState, user_id: Uuid) -> Result<Account, AuthError> {
    let mut conn = state.db.acquire().await?;
    let row = users::get_account(&mut conn, user_id).await?;
    decrypt_account(state, row)
}

pub(crate) async fn rename_account(
    state: &AppState,
    user_id: Uuid,
    display_name: DisplayName,
) -> Result<Account, AuthError> {
    let now = state.clock.now();
    let ciphertext = crypto::encrypt(&state.config.data_encryption_key, display_name.as_str());
    let mut conn = state.db.acquire().await?;
    let row = users::update_user_display_name(&mut conn, user_id, &ciphertext, now).await?;
    decrypt_account(state, row)
}

pub(crate) async fn replace_avatar_key(
    state: &AppState,
    user_id: Uuid,
    avatar_key: Option<String>,
) -> Result<(Account, Option<String>), AuthError> {
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let previous = users::lock_user_avatar_key(&mut tx, user_id).await?;
    let row = users::update_user_avatar_key(&mut tx, user_id, avatar_key.as_deref(), now).await?;
    tx.commit().await?;
    Ok((decrypt_account(state, row)?, previous))
}

fn decrypt_account(state: &AppState, row: AccountRow) -> Result<Account, AuthError> {
    let key = &state.config.data_encryption_key;
    Ok(Account {
        id: row.id,
        email: crypto::decrypt(key, &row.email_ciphertext)?,
        display_name: crypto::decrypt(key, &row.display_name_ciphertext)?,
        avatar_key: row.avatar_key,
        created_at: row.created_at,
    })
}
