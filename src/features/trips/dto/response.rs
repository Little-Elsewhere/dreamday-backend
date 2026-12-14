use serde::Serialize;

use crate::features::profile::PublicProfile;
use crate::features::trips::db::trips::{MemberTrip, PublicTripRow};

#[derive(Serialize)]
pub(crate) struct TripResponse {
    #[serde(flatten)]
    pub(crate) trip: MemberTrip,
    pub(crate) cover_url: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct PublicTripResponse {
    #[serde(flatten)]
    pub(crate) trip: PublicTripRow,
    pub(crate) cover_url: Option<String>,
    pub(crate) author: PublicProfile,
}
