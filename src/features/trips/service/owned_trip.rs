use sqlx::PgConnection;
use uuid::Uuid;

use crate::features::trips::db;
use crate::features::trips::error::TripError;
use crate::features::trips::model::TripRole;

pub(super) async fn lock_owned_trip(
    conn: &mut PgConnection,
    trip_id: Uuid,
    user_id: Uuid,
) -> Result<(), TripError> {
    match db::trips::lock_member_role(conn, trip_id, user_id).await? {
        Some(TripRole::Owner) => Ok(()),
        Some(TripRole::Member) => Err(TripError::OwnerOnly),
        None => Err(TripError::NotFound),
    }
}
