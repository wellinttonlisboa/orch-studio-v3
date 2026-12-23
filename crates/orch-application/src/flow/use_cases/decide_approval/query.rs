pub struct DecideApprovalQuery {
    pub project_id: String,
    pub approval_id: String,
    pub decision: String,
    pub decided_by: String,
    pub rationale: Option<String>,
}
