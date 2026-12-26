//! [`SaveProjectAgentOverrideQuery`].

use crate::agent_profile::parse_project_agent_override::ProjectAgentOverrideInput;

/// `SaveProjectAgentOverrideQuery`.
pub struct SaveProjectAgentOverrideQuery {
    /// `project_id` field.
    pub project_id: String,
    /// Override field tokens.
    pub fields: ProjectAgentOverrideInput,
}
