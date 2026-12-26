//! [`UpdateAgentProfileQuery`].

use crate::agent_profile::parse_agent_profile_fields::AgentProfileFieldInput;

/// Updates an existing global profile (builtins allow field edits, not deletion).
pub struct UpdateAgentProfileQuery {
    /// `fields` field.
    pub fields: AgentProfileFieldInput,
}
