//! [`SessionWatchdogPolicy`] — quiet / stop thresholds.

use super::session_input_mode::SessionInputMode;

/// Per-session watchdog and input behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionWatchdogPolicy {
    /// Seconds without activity before `Quiet`.
    pub quiet_after_secs: u32,
    /// Grace seconds when stopping a stalled session.
    pub stop_grace_secs: u32,
    /// Steer vs queue for composer input.
    pub input_mode: SessionInputMode,
}

impl Default for SessionWatchdogPolicy {
    fn default() -> Self {
        Self { quiet_after_secs: 120, stop_grace_secs: 15, input_mode: SessionInputMode::Steer }
    }
}
