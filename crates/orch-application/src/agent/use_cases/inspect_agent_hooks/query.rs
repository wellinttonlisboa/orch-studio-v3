//! Inbound query.

/// Input for the use case.
pub struct InspectAgentHooksQuery {
    /// Registered project id.
    pub project_id: String,
    /// When set, inspect hooks only for this agent kind slug.
    pub agent_kind: Option<String>,
}
