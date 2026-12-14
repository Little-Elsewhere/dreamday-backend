use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::features::profile::PublicProfile;
use crate::features::trips::db::trips::{MemberTrip, PublicTripRow};
use crate::features::trips::model::{TripRole, Visibility};

#[derive(Serialize)]
pub(crate) struct TripResponse {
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
    pub(crate) cover_url: Option<String>,
    pub(crate) created_at: DateTime<Utc>,
    pub(crate) updated_at: DateTime<Utc>,
    pub(crate) deleted_at: Option<DateTime<Utc>>,
}

impl From<MemberTrip> for TripResponse {
    fn from(trip: MemberTrip) -> TripResponse {
        TripResponse {
            id: trip.id,
            name: trip.name,
            destination: trip.destination,
            description: trip.description,
            start_date: trip.start_date,
            end_date: trip.end_date,
            default_timezone: trip.default_timezone,
            currency: trip.currency,
            visibility: trip.visibility,
            role: trip.role,
            cover_url: None,
            created_at: trip.created_at,
            updated_at: trip.updated_at,
            deleted_at: trip.deleted_at,
        }
    }
}

#[derive(Serialize)]
pub(crate) struct PublicTripResponse {
    pub(crate) id: Uuid,
    pub(crate) name: String,
    pub(crate) destination: Option<String>,
    pub(crate) description: Option<String>,
    pub(crate) start_date: NaiveDate,
    pub(crate) end_date: NaiveDate,
    pub(crate) default_timezone: String,
    pub(crate) currency: String,
    pub(crate) cover_url: Option<String>,
    pub(crate) author: PublicProfile,
}

impl PublicTripResponse {
    pub(crate) fn new(trip: PublicTripRow, author: PublicProfile) -> PublicTripResponse {
        PublicTripResponse {
            id: trip.id,
            name: trip.name,
            destination: trip.destination,
            description: trip.description,
            start_date: trip.start_date,
            end_date: trip.end_date,
            default_timezone: trip.default_timezone,
            currency: trip.currency,
            cover_url: None,
            author,
        }
    }
}
