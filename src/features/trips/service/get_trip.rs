use uuid::Uuid;

use crate::app::AppState;
use crate::features::trips::db;
use crate::features::trips::db::trips::MemberTrip;
use crate::features::trips::error::TripError;

pub(crate) async fn get_trip(
    state: &AppState,
    trip_id: Uuid,
    user_id: Uuid,
) -> Result<MemberTrip, TripError> {
    let mut conn = state.db.acquire().await?;
    db::trips::find_member_trip(&mut conn, trip_id, user_id)
        .await?
        .ok_or(TripError::NotFound)
}

pub(crate) async fn list_trips(
    state: &AppState,
    user_id: Uuid,
) -> Result<Vec<MemberTrip>, TripError> {
    let mut conn = state.db.acquire().await?;
    Ok(db::trips::list_member_trips(&mut conn, user_id).await?)
}
