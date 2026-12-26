//! [`CreateAgentProfileQuery`].

use crate::agent_profile::parse_agent_profile_fields::AgentProfileFieldInput;

/// Creates a custom global agent profile.
pub struct CreateAgentProfileQuery {
    /// Validated field tokens.
    pub fields: AgentProfileFieldInput,
}
