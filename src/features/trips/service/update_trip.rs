use uuid::Uuid;

use crate::app::AppState;
use crate::features::trips::db;
use crate::features::trips::db::trips::MemberTrip;
use crate::features::trips::error::TripError;
use crate::features::trips::model::TripDetails;
use crate::features::trips::service::owned_trip::lock_owned_trip;

pub(crate) async fn update_trip(
    state: &AppState,
    trip_id: Uuid,
    user_id: Uuid,
    details: TripDetails,
) -> Result<MemberTrip, TripError> {
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    lock_owned_trip(&mut tx, trip_id, user_id).await?;
    let trip = db::trips::update_trip_details(&mut tx, trip_id, &details, now).await?;
    tx.commit().await?;
    Ok(trip)
}
