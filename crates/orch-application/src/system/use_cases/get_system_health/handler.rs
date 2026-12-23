//! [`GetSystemHealthHandler`].

use super::output::{GetSystemHealthOutput, SystemHealthStatus, WORKSPACE_VERSION};
use super::query::GetSystemHealthQuery;
use crate::shared::ports::Clock;

/// Builds health metadata using the clock port.
pub struct GetSystemHealthHandler<'a> {
    clock: &'a dyn Clock,
}

impl<'a> GetSystemHealthHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(clock: &'a dyn Clock) -> Self {
        Self { clock }
    }

    /// Executes the query.
    #[must_use]
    pub fn handle(&self, _query: GetSystemHealthQuery) -> GetSystemHealthOutput {
        GetSystemHealthOutput {
            version: WORKSPACE_VERSION.to_owned(),
            status: SystemHealthStatus::Ok,
            checked_at: self.clock.now_rfc3339(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::ports::Clock;

    struct FixedClock;

    impl Clock for FixedClock {
        fn now_rfc3339(&self) -> String {
            "2026-01-01T00:00:00Z".to_owned()
        }

        fn unix_millis(&self) -> u64 {
            1_767_225_600_000
        }
    }

    #[test]
    fn uses_clock_and_version() {
        let clock = FixedClock;
        let handler = GetSystemHealthHandler::new(&clock);
        let out = handler.handle(GetSystemHealthQuery);
        assert_eq!(out.version, WORKSPACE_VERSION);
        assert_eq!(out.checked_at, "2026-01-01T00:00:00Z");
    }
}
