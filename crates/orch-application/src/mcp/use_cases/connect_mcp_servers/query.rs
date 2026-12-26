//! [`ConnectMcpServersQuery`].

use orch_domain::{AgentProfileSlug, ProjectId};

/// Asks for the servers of one agent run.
#[derive(Debug, Clone)]
pub struct ConnectMcpServersQuery {
    /// Project the agent works in.
    pub project_id: ProjectId,
    /// Profile that runs; `None` for free sessions.
    pub profile: Option<AgentProfileSlug>,
    /// Server ids chosen in the profile; empty means every enabled server.
    pub allowed: Vec<String>,
}
