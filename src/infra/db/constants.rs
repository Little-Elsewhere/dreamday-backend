use std::time::Duration;

pub(super) const MAX_CONNECTIONS: u32 = 5;
pub(super) const DB_ACQUIRE_TIMEOUT: Duration = Duration::from_secs(3);
