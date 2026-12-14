use uuid::Uuid;

use crate::app::AppState;
use crate::features::trips::db;
use crate::features::trips::db::trips::MemberTrip;
use crate::features::trips::error::TripError;
use crate::features::trips::model::{TripDetails, TripRole};

pub(crate) async fn create_trip(
    state: &AppState,
    owner_id: Uuid,
    details: TripDetails,
) -> Result<MemberTrip, TripError> {
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let trip = db::trips::insert_trip(&mut tx, owner_id, &details, now).await?;
    db::trip_members::insert_member(&mut tx, trip.id, owner_id, TripRole::Owner, now).await?;
    tx.commit().await?;
    Ok(trip)
}
