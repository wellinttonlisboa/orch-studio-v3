//! Execute rewind output.

use orch_domain::AgentSession;

/// Updated session after rewind.
pub struct ExecuteSessionRewindOutput {
    /// Session aggregate.
    pub session: AgentSession,
}
