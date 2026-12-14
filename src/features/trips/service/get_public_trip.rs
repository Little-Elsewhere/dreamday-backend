use uuid::Uuid;

use crate::app::AppState;
use crate::features::profile;
use crate::features::trips::db;
use crate::features::trips::dto::PublicTripResponse;
use crate::features::trips::error::TripError;
use crate::features::trips::service::cover::public_cover_url;

pub(crate) async fn get_public_trip(
    state: &AppState,
    trip_id: Uuid,
) -> Result<PublicTripResponse, TripError> {
    let trip = {
        let mut conn = state.db.acquire().await?;
        db::trips::find_public_trip(&mut conn, trip_id)
            .await?
            .ok_or(TripError::NotFound)?
    };
    let author = profile::public_profile(state, trip.owner_id).await?;
    let cover_url = trip
        .cover_key
        .as_deref()
        .map(|key| public_cover_url(state, key));
    Ok(PublicTripResponse {
        trip,
        cover_url,
        author,
    })
}
