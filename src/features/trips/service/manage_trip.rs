use uuid::Uuid;

use crate::app::AppState;
use crate::features::trips::db;
use crate::features::trips::db::trips::MemberTrip;
use crate::features::trips::error::TripError;
use crate::features::trips::model::{TripDetails, TripRole, Visibility};
use crate::features::trips::service::cover::{commit_moving_cover, cover_area, find_after_write};
use crate::features::trips::service::owned_trip::lock_owned_trip;

pub(crate) async fn create_trip(
    state: &AppState,
    owner_id: Uuid,
    details: TripDetails,
) -> Result<MemberTrip, TripError> {
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let trip_id = db::trips::insert_trip(&mut tx, owner_id, &details, now).await?;
    db::trip_members::insert_member(&mut tx, trip_id, owner_id, TripRole::Owner, now).await?;
    let trip = find_after_write(&mut tx, trip_id, owner_id).await?;
    tx.commit().await?;
    Ok(trip)
}

pub(crate) async fn update_trip(
    state: &AppState,
    trip_id: Uuid,
    user_id: Uuid,
    details: TripDetails,
) -> Result<MemberTrip, TripError> {
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    lock_owned_trip(&mut tx, trip_id, user_id).await?;
    db::trips::update_trip_details(&mut tx, trip_id, &details, now).await?;
    let trip = find_after_write(&mut tx, trip_id, user_id).await?;
    tx.commit().await?;
    Ok(trip)
}

pub(crate) async fn change_visibility(
    state: &AppState,
    trip_id: Uuid,
    user_id: Uuid,
    visibility: Visibility,
) -> Result<MemberTrip, TripError> {
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let owned = lock_owned_trip(&mut tx, trip_id, user_id).await?;
    db::trips::update_trip_visibility(&mut tx, trip_id, visibility, now).await?;
    let trip = find_after_write(&mut tx, trip_id, user_id).await?;
    commit_moving_cover(
        state,
        tx,
        owned.cover_key.as_deref(),
        cover_area(owned.visibility, false),
        cover_area(visibility, false),
    )
    .await?;
    Ok(trip)
}
