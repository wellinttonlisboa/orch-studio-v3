//! Query input for project agent defaults.

use std::collections::BTreeMap;

/// Replaces per-project agent CLI defaults.
pub struct UpdateProjectAgentDefaultsQuery {
    /// Registered project id.
    pub project_id: String,
    /// Optional project-wide default slug.
    pub project_agent_kind: Option<String>,
    /// Stage override slugs keyed by stage token.
    pub stage_agent_kinds: BTreeMap<String, String>,
}
