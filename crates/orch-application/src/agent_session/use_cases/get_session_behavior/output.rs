//! Get session behavior output.

use orch_domain::SessionWatchdogPolicy;

/// Effective policy.
pub struct GetSessionBehaviorOutput {
    /// Watchdog policy.
    pub policy: SessionWatchdogPolicy,
}
