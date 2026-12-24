//! [`StopAgentSessionOutput`].

use orch_domain::AgentSession;

/// Session after applying the stop request.
pub struct StopAgentSessionOutput {
    /// Updated session (status may be `stopped`).
    pub session: AgentSession,
}
