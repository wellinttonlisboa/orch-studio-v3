//! [`ListAgentProfilesOutput`].

use orch_domain::AgentProfile;

/// Global agent profile list.
pub struct ListAgentProfilesOutput {
    /// Profiles sorted by slug.
    pub items: Vec<AgentProfile>,
}
