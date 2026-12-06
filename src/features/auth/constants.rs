use std::ops::RangeInclusive;

use chrono::TimeDelta;

pub(super) const DISPLAY_NAME_LENGTH: RangeInclusive<usize> = 1..=50;
pub(super) const PASSWORD_LENGTH: RangeInclusive<usize> = 8..=128;

pub(super) const EMAIL_TOKEN_LIFETIME: TimeDelta = TimeDelta::minutes(15);
pub(super) const VERIFICATION_EMAIL_COOLDOWN: TimeDelta = TimeDelta::seconds(60);
pub(super) const TOKEN_BYTES: usize = 32;
