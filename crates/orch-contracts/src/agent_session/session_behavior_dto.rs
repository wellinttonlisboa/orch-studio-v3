//! Session behavior / watchdog policy wire type.

use orch_domain::SessionWatchdogPolicy;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Persisted session delivery behavior.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SessionBehaviorDto {
    /// Quiet threshold seconds.
    pub quiet_after_secs: u32,
    /// Stop grace seconds.
    pub stop_grace_secs: u32,
    /// `steer` or `queue`.
    pub input_mode: String,
}

impl From<SessionWatchdogPolicy> for SessionBehaviorDto {
    fn from(value: SessionWatchdogPolicy) -> Self {
        Self {
            quiet_after_secs: value.quiet_after_secs,
            stop_grace_secs: value.stop_grace_secs,
            input_mode: value.input_mode.as_str().to_owned(),
        }
    }
}
