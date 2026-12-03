mod fake;
mod system;

use chrono::{DateTime, Utc};

pub use fake::FakeClock;
pub use system::SystemClock;

pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
}
