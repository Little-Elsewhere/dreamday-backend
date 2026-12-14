use uuid::Uuid;

use crate::app::AppState;
use crate::features::trips::db;
use crate::features::trips::db::trips::MemberTrip;
use crate::features::trips::error::TripError;

pub(crate) async fn list_deleted_trips(
    state: &AppState,
    owner_id: Uuid,
) -> Result<Vec<MemberTrip>, TripError> {
    let mut conn = state.db.acquire().await?;
    Ok(db::trips::list_deleted_trips(&mut conn, owner_id).await?)
}
