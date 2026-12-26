//! [`SessionBehaviorRepository`] watchdog policy port.

use async_trait::async_trait;
use orch_domain::{AgentSessionId, SessionWatchdogPolicy};

use crate::shared::ports::PortError;

/// Per-session delivery behavior settings.
#[async_trait]
pub trait SessionBehaviorRepository: Send + Sync {
    /// Loads policy or defaults when unset.
    async fn get(&self, session_id: &AgentSessionId) -> Result<SessionWatchdogPolicy, PortError>;

    /// Persists policy.
    async fn save(
        &self,
        session_id: &AgentSessionId,
        policy: SessionWatchdogPolicy,
    ) -> Result<(), PortError>;
}
