//! Inbound query.

/// Input for the use case.
pub struct RequestApprovalQuery {
    /// Registered project id.
    pub project_id: String,
    /// Card requesting approval.
    pub card_id: String,
    /// Machine scope token for guardrails.
    pub scope_token: String,
    /// Human-readable scope label.
    pub scope_label: String,
    /// Whether unresolved status blocks flow gates.
    pub required: bool,
    /// Actor who opened the request.
    pub requested_by: String,
}
