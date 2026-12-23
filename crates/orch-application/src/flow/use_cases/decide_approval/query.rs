//! Inbound query.

/// Input for the use case.
pub struct DecideApprovalQuery {
    /// `project_id` field.
    pub project_id: String,
    /// `approval_id` field.
    pub approval_id: String,
    /// `decision` field.
    pub decision: String,
    /// `decided_by` field.
    pub decided_by: String,
    /// `rationale` field.
    pub rationale: Option<String>,
}
