use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::features::trips::model::TripRole;

pub(crate) async fn insert_member(
    conn: &mut PgConnection,
    trip_id: Uuid,
    user_id: Uuid,
    role: TripRole,
    created_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO trip_members (trip_id, user_id, role, created_at) VALUES ($1, $2, $3, $4)",
        trip_id,
        user_id,
        role as TripRole,
        created_at
    )
    .execute(conn)
    .await?;
    Ok(())
}
