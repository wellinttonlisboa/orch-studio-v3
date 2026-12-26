//! Get system health use case.

use crate::shared::ports::Clock;

/// Requests a health snapshot.
#[derive(Debug, Clone, Copy, Default)]
pub struct GetSystemHealthQuery;

/// Workspace semantic version (application constant).
pub const WORKSPACE_VERSION: &str = "3.0.0";

/// Coarse health classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemHealthStatus {
    /// Healthy.
    Ok,
    /// Degraded.
    Degraded,
    /// Unhealthy.
    Unhealthy,
}

/// Health snapshot returned by the use case.
#[derive(Debug, Clone, PartialEq, Eq)]
/// Result payload.
pub struct GetSystemHealthOutput {
    /// Workspace version string.
    pub version: String,
    /// Status token.
    pub status: SystemHealthStatus,
    /// RFC3339 timestamp from the injected [`crate::shared::ports::Clock`].
    pub checked_at: String,
}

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
