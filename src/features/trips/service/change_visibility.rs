use uuid::Uuid;

use crate::app::AppState;
use crate::features::trips::db;
use crate::features::trips::db::trips::MemberTrip;
use crate::features::trips::error::TripError;
use crate::features::trips::model::Visibility;
use crate::features::trips::service::owned_trip::lock_owned_trip;

pub(crate) async fn change_visibility(
    state: &AppState,
    trip_id: Uuid,
    user_id: Uuid,
    visibility: Visibility,
) -> Result<MemberTrip, TripError> {
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    lock_owned_trip(&mut tx, trip_id, user_id).await?;
    let trip = db::trips::update_trip_visibility(&mut tx, trip_id, visibility, now).await?;
    tx.commit().await?;
    Ok(trip)
}
