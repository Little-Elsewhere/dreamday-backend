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
