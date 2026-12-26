//! Update behavior output.

use orch_domain::SessionWatchdogPolicy;

/// Saved policy.
pub struct UpdateSessionBehaviorOutput {
    /// Effective policy.
    pub policy: SessionWatchdogPolicy,
}
