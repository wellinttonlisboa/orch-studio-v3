//! [`Clock`] adapter using `chrono` (edge crate only).

use application::shared::ports::Clock;
use chrono::Utc;

/// Production UTC clock.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_rfc3339(&self) -> String {
        Utc::now().to_rfc3339()
    }

    fn unix_millis(&self) -> u64 {
        let millis = Utc::now().timestamp_millis();
        u64::try_from(millis).unwrap_or(0)
    }
}
