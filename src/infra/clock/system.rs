use chrono::{DateTime, Utc};

use crate::infra::clock::Clock;

pub(crate) struct SystemClock;

impl Clock for SystemClock {
    #[expect(clippy::disallowed_methods)]
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[expect(clippy::disallowed_methods)]
    fn system_clock_returns_the_current_time() {
        let before = Utc::now();

        let now = SystemClock.now();

        assert!(now >= before);
        assert!(now <= Utc::now());
    }
}
