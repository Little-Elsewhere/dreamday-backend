use uuid::Uuid;

use crate::app::AppState;
use crate::features::auth::{self, AuthError};
use crate::features::profile::dto::PublicProfile;

pub(crate) async fn public_profile(
    state: &AppState,
    user_id: Uuid,
) -> Result<PublicProfile, AuthError> {
    let account = auth::get_account(state, user_id).await?;
    Ok(PublicProfile::new(account, &state.config.media_public_url))
}
