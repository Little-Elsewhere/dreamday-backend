use std::time::Duration;

pub(crate) const APP_URL: &str = "http://dreamday.test";
pub(crate) const MEDIA_PUBLIC_URL: &str = "http://media.dreamday.test/public";
pub(super) const CPU_SLOTS: usize = 5;
pub(super) const CPU_WAIT: Duration = Duration::from_millis(500);
pub(super) const ENCRYPTION_KEY: &str = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";
pub(super) const HMAC_KEY: &str = "AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI=";
