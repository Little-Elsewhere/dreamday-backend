use sqlx::PgConnection;
use uuid::Uuid;

use crate::features::trips::db;
use crate::features::trips::error::TripError;
use crate::features::trips::model::{TripRole, Visibility};

pub(super) struct OwnedTrip {
    pub(super) visibility: Visibility,
    pub(super) cover_key: Option<String>,
}

pub(super) async fn lock_owned_trip(
    conn: &mut PgConnection,
    trip_id: Uuid,
    user_id: Uuid,
) -> Result<OwnedTrip, TripError> {
    let access = db::trips::lock_trip_access(conn, trip_id, user_id)
        .await?
        .ok_or(TripError::NotFound)?;
    match access.role {
        TripRole::Owner => Ok(OwnedTrip {
            visibility: access.visibility,
            cover_key: access.cover_key,
        }),
        TripRole::Member => Err(TripError::OwnerOnly),
    }
}
