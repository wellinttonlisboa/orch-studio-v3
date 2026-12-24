//! [`GetAgentSessionOutput`].

use orch_domain::AgentSession;

/// Loaded session aggregate.
pub struct GetAgentSessionOutput {
    /// Session document.
    pub session: AgentSession,
}
