use crate::shared::crypto::SecretKey;

pub(super) const KEY: &str = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";
pub(super) const OTHER_KEY: &str = "AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI=";

pub(super) fn key(value: &str) -> SecretKey {
    SecretKey::from_base64(value).unwrap()
}
