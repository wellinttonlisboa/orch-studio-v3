use orch_domain::ApprovalRequest;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ApprovalDto {
    pub id: String,
    pub card_id: String,
    pub scope_token: String,
    pub scope_label: String,
    pub status: String,
    pub required: bool,
    pub requested_by: String,
    pub decided_by: Option<String>,
    pub rationale: Option<String>,
    pub created_at_unix_ms: i64,
    pub updated_at_unix_ms: i64,
}

impl From<ApprovalRequest> for ApprovalDto {
    fn from(value: ApprovalRequest) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            card_id: value.card_id().as_str().to_owned(),
            scope_token: value.scope().token().to_owned(),
            scope_label: value.scope().label().to_owned(),
            status: value.status().as_str().to_owned(),
            required: value.required(),
            requested_by: value.requested_by().to_owned(),
            decided_by: value.decided_by().map(str::to_owned),
            rationale: value.rationale().map(str::to_owned),
            created_at_unix_ms: value.created_at_unix_ms(),
            updated_at_unix_ms: value.updated_at_unix_ms(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct RequestApprovalBody {
    pub card_id: String,
    pub scope_token: String,
    pub scope_label: String,
    pub required: bool,
    pub requested_by: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct DecideApprovalBody {
    pub decision: String,
    pub decided_by: String,
    pub rationale: Option<String>,
}
