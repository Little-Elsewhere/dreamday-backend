use uuid::Uuid;

use crate::app::AppState;
use crate::features::trips::db;
use crate::features::trips::db::trips::MemberTrip;
use crate::features::trips::error::TripError;

pub(crate) async fn restore_trip(
    state: &AppState,
    trip_id: Uuid,
    owner_id: Uuid,
) -> Result<MemberTrip, TripError> {
    let mut conn = state.db.acquire().await?;
    db::trips::update_deleted_trip_restored(&mut conn, trip_id, owner_id)
        .await?
        .ok_or(TripError::NotFound)
}
