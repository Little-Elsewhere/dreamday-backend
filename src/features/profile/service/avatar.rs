use axum::body::Bytes;
use uuid::Uuid;

use crate::app::AppState;
use crate::features::auth::{self, Account, CurrentUser};
use crate::features::profile::error::ProfileError;
use crate::features::profile::media::avatar::render_avatar;
use crate::infra::storage::StorageArea;

pub(crate) async fn replace_avatar(
    state: &AppState,
    current_user: CurrentUser,
    upload: Bytes,
) -> Result<Account, ProfileError> {
    let avatar = state
        .cpu_limiter
        .run(move || render_avatar(&upload))
        .await??;
    let key = format!("avatars/{}.webp", Uuid::new_v4());
    state
        .storage
        .put(StorageArea::Public, &key, avatar, "image/webp")
        .await?;
    let (account, previous) =
        auth::replace_avatar_key(state, current_user.user_id, Some(key)).await?;
    archive(state, current_user.user_id, previous).await;
    Ok(account)
}

pub(crate) async fn remove_avatar(
    state: &AppState,
    current_user: CurrentUser,
) -> Result<Account, ProfileError> {
    let (account, previous) = auth::replace_avatar_key(state, current_user.user_id, None).await?;
    archive(state, current_user.user_id, previous).await;
    Ok(account)
}

async fn archive(state: &AppState, user_id: Uuid, previous: Option<String>) {
    let Some(key) = previous else {
        return;
    };
    let archived = format!("archive/avatars/{user_id}/{key}");
    if let Err(error) = state
        .storage
        .move_file(
            (StorageArea::Public, &key),
            (StorageArea::Private, &archived),
        )
        .await
    {
        tracing::error!(%error, key, "replaced avatar was not archived");
    }
}
