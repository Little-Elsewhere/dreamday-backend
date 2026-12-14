use iso_currency::Currency;

use crate::features::trips::error::TripFieldError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CurrencyCode(Currency);

impl CurrencyCode {
    pub(crate) fn parse(value: &str) -> Result<CurrencyCode, TripFieldError> {
        Currency::from_code(value)
            .filter(|currency| currency.code() == value)
            .map(CurrencyCode)
            .ok_or(TripFieldError::CurrencyInvalid)
    }

    pub(crate) fn as_str(self) -> &'static str {
        self.0.code()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_codes_are_valid() {
        for code in ["VND", "USD", "EUR", "JPY"] {
            assert_eq!(CurrencyCode::parse(code).unwrap().as_str(), code);
        }
    }

    #[test]
    fn unknown_or_lowercase_codes_are_invalid() {
        for code in ["ABC", "vnd", "VN", ""] {
            assert_eq!(
                CurrencyCode::parse(code),
                Err(TripFieldError::CurrencyInvalid),
                "{code}"
            );
        }
    }
}
