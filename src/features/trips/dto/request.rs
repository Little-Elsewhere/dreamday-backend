use chrono::NaiveDate;
use serde::Deserialize;

use crate::features::trips::model::{
    CurrencyCode, TimeZoneName, TripDates, TripDescription, TripDestination, TripDetails, TripName,
    Visibility,
};
use crate::http::validation::FieldErrors;

#[derive(Deserialize)]
pub(crate) struct TripRequest {
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) destination: Option<String>,
    #[serde(default)]
    pub(crate) description: Option<String>,
    pub(crate) start_date: NaiveDate,
    pub(crate) end_date: NaiveDate,
    pub(crate) default_timezone: String,
    pub(crate) currency: String,
}

impl TryFrom<TripRequest> for TripDetails {
    type Error = FieldErrors;

    fn try_from(request: TripRequest) -> Result<TripDetails, FieldErrors> {
        let name = TripName::parse(&request.name);
        let destination = TripDestination::parse(request.destination.as_deref());
        let description = TripDescription::parse(request.description.as_deref());
        let dates = TripDates::parse(request.start_date, request.end_date);
        let default_timezone = TimeZoneName::parse(&request.default_timezone);
        let currency = CurrencyCode::parse(&request.currency);

        match (
            name,
            destination,
            description,
            dates,
            default_timezone,
            currency,
        ) {
            (
                Ok(name),
                Ok(destination),
                Ok(description),
                Ok(dates),
                Ok(default_timezone),
                Ok(currency),
            ) => Ok(TripDetails {
                name,
                destination,
                description,
                dates,
                default_timezone,
                currency,
            }),
            (name, destination, description, dates, default_timezone, currency) => {
                let mut errors = FieldErrors::default();
                for (field, error) in [
                    ("name", name.err()),
                    ("destination", destination.err()),
                    ("description", description.err()),
                    ("end_date", dates.err()),
                    ("default_timezone", default_timezone.err()),
                    ("currency", currency.err()),
                ] {
                    if let Some(code) = error {
                        errors.add(field, [code]);
                    }
                }
                Err(errors)
            }
        }
    }
}

#[derive(Deserialize)]
pub(crate) struct VisibilityRequest {
    pub(crate) visibility: Visibility,
}
