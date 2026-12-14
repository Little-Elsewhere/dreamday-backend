use std::ops::RangeInclusive;

pub(super) const TRIP_NAME_LENGTH: RangeInclusive<usize> = 1..=100;
pub(super) const MAX_DESTINATION_LENGTH: usize = 100;
pub(super) const MAX_DESCRIPTION_LENGTH: usize = 2000;
pub(super) const MAX_TRIP_DAYS: i64 = 365;
pub(super) const COVER_MAX_WIDTH: u32 = 1600;
pub(super) const COVER_URL_LIFETIME: std::time::Duration = std::time::Duration::from_secs(15 * 60);
