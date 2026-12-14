use crate::features::trips::model::{
    CurrencyCode, TimeZoneName, TripDates, TripDescription, TripDestination, TripName,
};

#[derive(Debug)]
pub(crate) struct TripDetails {
    pub(crate) name: TripName,
    pub(crate) destination: Option<TripDestination>,
    pub(crate) description: Option<TripDescription>,
    pub(crate) dates: TripDates,
    pub(crate) default_timezone: TimeZoneName,
    pub(crate) currency: CurrencyCode,
}
