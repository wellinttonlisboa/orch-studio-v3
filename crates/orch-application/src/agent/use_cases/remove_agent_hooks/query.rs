//! Inbound query.

/// Input for the use case.
pub struct RemoveAgentHooksQuery {
    /// Registered project id.
    pub project_id: String,
    /// When set, remove hooks only for this agent kind slug.
    pub agent_kind: Option<String>,
}
