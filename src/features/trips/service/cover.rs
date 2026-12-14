use axum::body::Bytes;
use sqlx::{PgConnection, Postgres, Transaction};
use uuid::Uuid;

use crate::app::AppState;
use crate::features::trips::constants::COVER_URL_LIFETIME;
use crate::features::trips::db;
use crate::features::trips::db::trips::MemberTrip;
use crate::features::trips::error::TripError;
use crate::features::trips::media::cover::render_cover;
use crate::features::trips::model::Visibility;
use crate::features::trips::service::owned_trip::lock_owned_trip;
use crate::infra::storage::StorageArea;

pub(super) fn cover_area(visibility: Visibility, deleted: bool) -> StorageArea {
    if visibility == Visibility::Public && !deleted {
        StorageArea::Public
    } else {
        StorageArea::Private
    }
}

pub(crate) fn public_cover_url(state: &AppState, key: &str) -> String {
    format!("{}/{key}", state.config.media_public_url)
}

pub(crate) async fn cover_url(
    state: &AppState,
    trip: &MemberTrip,
) -> Result<Option<String>, TripError> {
    let Some(key) = trip.cover_key.as_deref() else {
        return Ok(None);
    };
    let url = match cover_area(trip.visibility, trip.deleted_at.is_some()) {
        StorageArea::Public => public_cover_url(state, key),
        StorageArea::Private => {
            state
                .storage
                .presign_private_get(key, COVER_URL_LIFETIME)
                .await?
        }
    };
    Ok(Some(url))
}

pub(super) async fn commit_moving_cover(
    state: &AppState,
    tx: Transaction<'_, Postgres>,
    cover_key: Option<&str>,
    from: StorageArea,
    to: StorageArea,
) -> Result<(), TripError> {
    let Some(key) = cover_key.filter(|_| from != to) else {
        tx.commit().await?;
        return Ok(());
    };
    if to == StorageArea::Private {
        state.storage.move_file((from, key), (to, key)).await?;
        tx.commit().await?;
    } else {
        tx.commit().await?;
        if let Err(error) = state.storage.move_file((from, key), (to, key)).await {
            tracing::error!(%error, key, "cover was not moved to the public area");
        }
    }
    Ok(())
}

pub(crate) async fn replace_cover(
    state: &AppState,
    trip_id: Uuid,
    user_id: Uuid,
    upload: Bytes,
) -> Result<MemberTrip, TripError> {
    let cover = state
        .cpu_limiter
        .run(move || render_cover(&upload))
        .await??;
    let key = format!("covers/{}.webp", Uuid::new_v4());
    set_cover(state, trip_id, user_id, Some((key, cover))).await
}

pub(crate) async fn remove_cover(
    state: &AppState,
    trip_id: Uuid,
    user_id: Uuid,
) -> Result<MemberTrip, TripError> {
    set_cover(state, trip_id, user_id, None).await
}

async fn set_cover(
    state: &AppState,
    trip_id: Uuid,
    user_id: Uuid,
    cover: Option<(String, Vec<u8>)>,
) -> Result<MemberTrip, TripError> {
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let owned = lock_owned_trip(&mut tx, trip_id, user_id).await?;
    let area = cover_area(owned.visibility, false);
    let new_key = match cover {
        Some((key, bytes)) => {
            state.storage.put(area, &key, bytes, "image/webp").await?;
            Some(key)
        }
        None => None,
    };
    db::trips::update_trip_cover_key(&mut tx, trip_id, new_key.as_deref(), now).await?;
    let trip = find_after_write(&mut tx, trip_id, user_id).await?;
    tx.commit().await?;
    if let Some(previous) = owned.cover_key {
        archive_cover(state, trip_id, area, &previous).await;
    }
    Ok(trip)
}

pub(super) async fn find_after_write(
    conn: &mut PgConnection,
    trip_id: Uuid,
    user_id: Uuid,
) -> Result<MemberTrip, TripError> {
    db::trips::find_member_trip(conn, trip_id, user_id)
        .await?
        .ok_or(TripError::NotFound)
}

async fn archive_cover(state: &AppState, trip_id: Uuid, area: StorageArea, key: &str) {
    let archived = format!("archive/covers/{trip_id}/{key}");
    if let Err(error) = state
        .storage
        .move_file((area, key), (StorageArea::Private, &archived))
        .await
    {
        tracing::error!(%error, key, "replaced cover was not archived");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_public_trip_that_is_not_deleted_keeps_its_cover_public() {
        assert_eq!(cover_area(Visibility::Public, false), StorageArea::Public);
        assert_eq!(cover_area(Visibility::Public, true), StorageArea::Private);
        assert_eq!(cover_area(Visibility::Private, false), StorageArea::Private);
        assert_eq!(cover_area(Visibility::Private, true), StorageArea::Private);
    }
}
