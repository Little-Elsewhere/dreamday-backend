use chrono::NaiveDate;

use crate::features::trips::constants::MAX_TRIP_DAYS;
use crate::features::trips::error::TripFieldError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TripDates {
    start: NaiveDate,
    end: NaiveDate,
}

impl TripDates {
    pub(crate) fn parse(start: NaiveDate, end: NaiveDate) -> Result<TripDates, TripFieldError> {
        if end < start {
            return Err(TripFieldError::EndDateBeforeStart);
        }
        if (end - start).num_days() + 1 > MAX_TRIP_DAYS {
            return Err(TripFieldError::TripTooLong);
        }
        Ok(TripDates { start, end })
    }

    pub(crate) fn start(self) -> NaiveDate {
        self.start
    }

    pub(crate) fn end(self) -> NaiveDate {
        self.end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(value: &str) -> NaiveDate {
        value.parse().unwrap()
    }

    #[test]
    fn a_one_day_trip_is_valid() {
        assert!(TripDates::parse(date("2027-01-10"), date("2027-01-10")).is_ok());
    }

    #[test]
    fn the_end_cannot_be_before_the_start() {
        assert_eq!(
            TripDates::parse(date("2027-01-14"), date("2027-01-10")),
            Err(TripFieldError::EndDateBeforeStart)
        );
    }

    #[test]
    fn a_trip_lasts_at_most_365_days_counting_both_ends() {
        assert!(TripDates::parse(date("2028-01-01"), date("2028-12-30")).is_ok());
        assert_eq!(
            TripDates::parse(date("2028-01-01"), date("2028-12-31")),
            Err(TripFieldError::TripTooLong)
        );
    }
}
