use chrono_tz::Tz;

use crate::features::trips::error::TripFieldError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TimeZoneName(Tz);

impl TimeZoneName {
    pub(crate) fn parse(value: &str) -> Result<TimeZoneName, TripFieldError> {
        value
            .parse::<Tz>()
            .map(TimeZoneName)
            .map_err(|_| TripFieldError::TimezoneInvalid)
    }

    pub(crate) fn as_str(self) -> &'static str {
        self.0.name()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iana_names_are_valid() {
        for name in [
            "Asia/Ho_Chi_Minh",
            "Europe/Paris",
            "America/New_York",
            "UTC",
        ] {
            assert_eq!(TimeZoneName::parse(name).unwrap().as_str(), name);
        }
    }

    #[test]
    fn offsets_and_unknown_names_are_invalid() {
        for name in ["GMT+7", "+07:00", "asia/ho_chi_minh", "Mars/Olympus", ""] {
            assert_eq!(
                TimeZoneName::parse(name),
                Err(TripFieldError::TimezoneInvalid),
                "{name}"
            );
        }
    }
}
