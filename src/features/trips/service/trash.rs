use uuid::Uuid;

use crate::app::AppState;
use crate::features::trips::db;
use crate::features::trips::db::trips::MemberTrip;
use crate::features::trips::error::TripError;
use crate::features::trips::service::cover::{commit_moving_cover, cover_area, find_after_write};
use crate::features::trips::service::owned_trip::lock_owned_trip;

pub(crate) async fn delete_trip(
    state: &AppState,
    trip_id: Uuid,
    user_id: Uuid,
) -> Result<(), TripError> {
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let owned = lock_owned_trip(&mut tx, trip_id, user_id).await?;
    db::trips::update_trip_deleted_at(&mut tx, trip_id, now).await?;
    commit_moving_cover(
        state,
        tx,
        owned.cover_key.as_deref(),
        cover_area(owned.visibility, false),
        cover_area(owned.visibility, true),
    )
    .await
}

pub(crate) async fn list_deleted_trips(
    state: &AppState,
    owner_id: Uuid,
) -> Result<Vec<MemberTrip>, TripError> {
    let mut conn = state.db.acquire().await?;
    Ok(db::trips::list_deleted_trips(&mut conn, owner_id).await?)
}

pub(crate) async fn restore_trip(
    state: &AppState,
    trip_id: Uuid,
    owner_id: Uuid,
) -> Result<MemberTrip, TripError> {
    let mut tx = state.db.begin().await?;
    if !db::trips::update_deleted_trip_restored(&mut tx, trip_id, owner_id).await? {
        return Err(TripError::NotFound);
    }
    let trip = find_after_write(&mut tx, trip_id, owner_id).await?;
    commit_moving_cover(
        state,
        tx,
        trip.cover_key.as_deref(),
        cover_area(trip.visibility, true),
        cover_area(trip.visibility, false),
    )
    .await?;
    Ok(trip)
}
