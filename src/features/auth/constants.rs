use std::ops::RangeInclusive;

use chrono::TimeDelta;

pub(super) const DISPLAY_NAME_LENGTH: RangeInclusive<usize> = 1..=50;
pub(super) const PASSWORD_LENGTH: RangeInclusive<usize> = 8..=128;
pub(super) const MAX_LOGIN_PASSWORD_BYTES: usize = 2048;

pub(super) const EMAIL_TOKEN_LIFETIME: TimeDelta = TimeDelta::minutes(15);
pub(super) const EMAIL_TOKEN_COOLDOWN: TimeDelta = TimeDelta::seconds(60);
pub(super) const TOKEN_BYTES: usize = 32;

pub(super) const LOGIN_MAX_FAILURES: i32 = 5;
pub(super) const LOGIN_LOCK_DURATION: TimeDelta = TimeDelta::minutes(30);
pub(super) const SESSION_LIFETIME: TimeDelta = TimeDelta::days(30);
