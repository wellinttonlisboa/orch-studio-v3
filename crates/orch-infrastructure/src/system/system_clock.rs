//! [`Clock`] adapter using `chrono` (edge crate only).

use chrono::Utc;
use orch_application::shared::ports::Clock;

/// Production UTC clock.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_rfc3339(&self) -> String {
        Utc::now().to_rfc3339()
    }
}
