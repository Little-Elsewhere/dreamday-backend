use chrono::{DateTime, NaiveDate, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::features::trips::model::{TripDetails, TripRole, Visibility};

pub(crate) struct MemberTrip {
    pub(crate) id: Uuid,
    pub(crate) name: String,
    pub(crate) destination: Option<String>,
    pub(crate) description: Option<String>,
    pub(crate) start_date: NaiveDate,
    pub(crate) end_date: NaiveDate,
    pub(crate) default_timezone: String,
    pub(crate) currency: String,
    pub(crate) visibility: Visibility,
    pub(crate) role: TripRole,
    pub(crate) created_at: DateTime<Utc>,
    pub(crate) updated_at: DateTime<Utc>,
    pub(crate) deleted_at: Option<DateTime<Utc>>,
}

pub(crate) async fn insert_trip(
    conn: &mut PgConnection,
    owner_id: Uuid,
    details: &TripDetails,
    created_at: DateTime<Utc>,
) -> Result<MemberTrip, sqlx::Error> {
    sqlx::query_as!(
        MemberTrip,
        r#"INSERT INTO trips (owner_id, name, destination, description, start_date, end_date,
                              default_timezone, currency, visibility, created_at, updated_at)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $10)
           RETURNING id, name, destination, description, start_date, end_date, default_timezone,
                     currency, visibility AS "visibility: Visibility",
                     'owner' AS "role!: TripRole", created_at, updated_at, deleted_at"#,
        owner_id,
        details.name.as_str(),
        details.destination.as_ref().map(|value| value.as_str()),
        details.description.as_ref().map(|value| value.as_str()),
        details.dates.start(),
        details.dates.end(),
        details.default_timezone.as_str(),
        details.currency.as_str(),
        Visibility::Private as Visibility,
        created_at
    )
    .fetch_one(conn)
    .await
}

pub(crate) async fn list_member_trips(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> Result<Vec<MemberTrip>, sqlx::Error> {
    sqlx::query_as!(
        MemberTrip,
        r#"SELECT t.id, t.name, t.destination, t.description, t.start_date, t.end_date,
                  t.default_timezone, t.currency, t.visibility AS "visibility: Visibility",
                  m.role AS "role: TripRole", t.created_at, t.updated_at, t.deleted_at
           FROM trips t JOIN trip_members m ON m.trip_id = t.id
           WHERE m.user_id = $1 AND t.deleted_at IS NULL
           ORDER BY t.start_date DESC, t.created_at DESC"#,
        user_id
    )
    .fetch_all(conn)
    .await
}

pub(crate) async fn find_member_trip(
    conn: &mut PgConnection,
    trip_id: Uuid,
    user_id: Uuid,
) -> Result<Option<MemberTrip>, sqlx::Error> {
    sqlx::query_as!(
        MemberTrip,
        r#"SELECT t.id, t.name, t.destination, t.description, t.start_date, t.end_date,
                  t.default_timezone, t.currency, t.visibility AS "visibility: Visibility",
                  m.role AS "role: TripRole", t.created_at, t.updated_at, t.deleted_at
           FROM trips t JOIN trip_members m ON m.trip_id = t.id
           WHERE t.id = $1 AND m.user_id = $2 AND t.deleted_at IS NULL"#,
        trip_id,
        user_id
    )
    .fetch_optional(conn)
    .await
}

pub(crate) struct PublicTripRow {
    pub(crate) id: Uuid,
    pub(crate) owner_id: Uuid,
    pub(crate) name: String,
    pub(crate) destination: Option<String>,
    pub(crate) description: Option<String>,
    pub(crate) start_date: NaiveDate,
    pub(crate) end_date: NaiveDate,
    pub(crate) default_timezone: String,
    pub(crate) currency: String,
}

pub(crate) async fn find_public_trip(
    conn: &mut PgConnection,
    trip_id: Uuid,
) -> Result<Option<PublicTripRow>, sqlx::Error> {
    sqlx::query_as!(
        PublicTripRow,
        "SELECT id, owner_id, name, destination, description, start_date, end_date,
                default_timezone, currency
         FROM trips
         WHERE id = $1 AND visibility = 'public' AND deleted_at IS NULL",
        trip_id
    )
    .fetch_optional(conn)
    .await
}

pub(crate) async fn lock_member_trip(
    conn: &mut PgConnection,
    trip_id: Uuid,
    user_id: Uuid,
) -> Result<Option<MemberTrip>, sqlx::Error> {
    sqlx::query_as!(
        MemberTrip,
        r#"SELECT t.id, t.name, t.destination, t.description, t.start_date, t.end_date,
                  t.default_timezone, t.currency, t.visibility AS "visibility: Visibility",
                  m.role AS "role: TripRole", t.created_at, t.updated_at, t.deleted_at
           FROM trips t JOIN trip_members m ON m.trip_id = t.id
           WHERE t.id = $1 AND m.user_id = $2 AND t.deleted_at IS NULL
           FOR UPDATE OF t"#,
        trip_id,
        user_id
    )
    .fetch_optional(conn)
    .await
}

pub(crate) async fn update_trip_details(
    conn: &mut PgConnection,
    trip_id: Uuid,
    details: &TripDetails,
    updated_at: DateTime<Utc>,
) -> Result<MemberTrip, sqlx::Error> {
    sqlx::query_as!(
        MemberTrip,
        r#"UPDATE trips
           SET name = $2, destination = $3, description = $4, start_date = $5, end_date = $6,
               default_timezone = $7, currency = $8, updated_at = $9
           WHERE id = $1
           RETURNING id, name, destination, description, start_date, end_date, default_timezone,
                     currency, visibility AS "visibility: Visibility",
                     'owner' AS "role!: TripRole", created_at, updated_at, deleted_at"#,
        trip_id,
        details.name.as_str(),
        details.destination.as_ref().map(|value| value.as_str()),
        details.description.as_ref().map(|value| value.as_str()),
        details.dates.start(),
        details.dates.end(),
        details.default_timezone.as_str(),
        details.currency.as_str(),
        updated_at
    )
    .fetch_one(conn)
    .await
}

pub(crate) async fn update_trip_visibility(
    conn: &mut PgConnection,
    trip_id: Uuid,
    visibility: Visibility,
    updated_at: DateTime<Utc>,
) -> Result<MemberTrip, sqlx::Error> {
    sqlx::query_as!(
        MemberTrip,
        r#"UPDATE trips SET visibility = $2, updated_at = $3
           WHERE id = $1
           RETURNING id, name, destination, description, start_date, end_date, default_timezone,
                     currency, visibility AS "visibility: Visibility",
                     'owner' AS "role!: TripRole", created_at, updated_at, deleted_at"#,
        trip_id,
        visibility as Visibility,
        updated_at
    )
    .fetch_one(conn)
    .await
}

pub(crate) async fn list_deleted_trips(
    conn: &mut PgConnection,
    owner_id: Uuid,
) -> Result<Vec<MemberTrip>, sqlx::Error> {
    sqlx::query_as!(
        MemberTrip,
        r#"SELECT id, name, destination, description, start_date, end_date, default_timezone,
                  currency, visibility AS "visibility: Visibility",
                  'owner' AS "role!: TripRole", created_at, updated_at, deleted_at
           FROM trips
           WHERE owner_id = $1 AND deleted_at IS NOT NULL
           ORDER BY deleted_at DESC"#,
        owner_id
    )
    .fetch_all(conn)
    .await
}

pub(crate) async fn update_trip_deleted_at(
    conn: &mut PgConnection,
    trip_id: Uuid,
    deleted_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE trips SET deleted_at = $2 WHERE id = $1",
        trip_id,
        deleted_at
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub(crate) async fn update_deleted_trip_restored(
    conn: &mut PgConnection,
    trip_id: Uuid,
    owner_id: Uuid,
) -> Result<Option<MemberTrip>, sqlx::Error> {
    sqlx::query_as!(
        MemberTrip,
        r#"UPDATE trips SET deleted_at = NULL
           WHERE id = $1 AND owner_id = $2 AND deleted_at IS NOT NULL
           RETURNING id, name, destination, description, start_date, end_date, default_timezone,
                     currency, visibility AS "visibility: Visibility",
                     'owner' AS "role!: TripRole", created_at, updated_at, deleted_at"#,
        trip_id,
        owner_id
    )
    .fetch_optional(conn)
    .await
}
