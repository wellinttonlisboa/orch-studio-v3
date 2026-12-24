//! [`CreateAgentSessionOutput`].

use orch_domain::AgentSession;

/// Created session aggregate.
pub struct CreateAgentSessionOutput {
    /// Persisted session.
    pub session: AgentSession,
}
