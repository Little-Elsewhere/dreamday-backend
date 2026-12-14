use uuid::Uuid;

use crate::app::AppState;
use crate::features::trips::db;
use crate::features::trips::error::TripError;
use crate::features::trips::service::owned_trip::lock_owned_trip;

pub(crate) async fn delete_trip(
    state: &AppState,
    trip_id: Uuid,
    user_id: Uuid,
) -> Result<(), TripError> {
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    lock_owned_trip(&mut tx, trip_id, user_id).await?;
    db::trips::update_trip_deleted_at(&mut tx, trip_id, now).await?;
    tx.commit().await?;
    Ok(())
}
