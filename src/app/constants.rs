use std::time::Duration;

pub(super) const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
pub(super) const CPU_WAIT_TIMEOUT: Duration = Duration::from_secs(5);
pub(super) const MAX_CPU_SLOTS: usize = 5;
pub(super) const SHUTDOWN_DRAIN_TIMEOUT: Duration = Duration::from_secs(8);
