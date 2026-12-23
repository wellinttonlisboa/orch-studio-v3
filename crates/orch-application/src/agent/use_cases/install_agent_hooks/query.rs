//! Inbound query.

/// Input for the use case.
pub struct InstallAgentHooksQuery {
    /// Registered project id.
    pub project_id: String,
    /// When set, install hooks only for this agent kind slug.
    pub agent_kind: Option<String>,
}
