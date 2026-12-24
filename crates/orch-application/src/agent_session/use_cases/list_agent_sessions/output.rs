//! [`ListAgentSessionsOutput`].

use orch_domain::AgentSession;

/// Sessions for a project.
pub struct ListAgentSessionsOutput {
    /// Newest-first sessions.
    pub sessions: Vec<AgentSession>,
}
