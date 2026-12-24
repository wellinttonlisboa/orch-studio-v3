//! [`SendAgentSessionMessageOutput`].

use orch_domain::AgentSession;

/// Session state after the turn completes.
pub struct SendAgentSessionMessageOutput {
    /// Updated session including new messages.
    pub session: AgentSession,
}
