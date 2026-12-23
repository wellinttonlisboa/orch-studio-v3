//! Query input.

pub struct RequestApprovalQuery {
    pub project_id: String,
    pub card_id: String,
    pub scope_token: String,
    pub scope_label: String,
    pub required: bool,
    pub requested_by: String,
}
