use sqlx::PgConnection;
use uuid::Uuid;

use crate::features::trips::db;
use crate::features::trips::db::trips::MemberTrip;
use crate::features::trips::error::TripError;
use crate::features::trips::model::TripRole;

pub(super) async fn lock_owned_trip(
    conn: &mut PgConnection,
    trip_id: Uuid,
    user_id: Uuid,
) -> Result<MemberTrip, TripError> {
    let trip = db::trips::lock_member_trip(conn, trip_id, user_id)
        .await?
        .ok_or(TripError::NotFound)?;
    if trip.role == TripRole::Owner {
        Ok(trip)
    } else {
        Err(TripError::OwnerOnly)
    }
}
