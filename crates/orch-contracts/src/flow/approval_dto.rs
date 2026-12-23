//! Transport DTO.

use orch_domain::ApprovalRequest;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
/// JSON-serializable DTO.
pub struct ApprovalDto {
    /// `id` field.
    pub id: String,
    /// `card_id` field.
    pub card_id: String,
    /// `scope_token` field.
    pub scope_token: String,
    /// `scope_label` field.
    pub scope_label: String,
    /// `status` field.
    pub status: String,
    /// `required` field.
    pub required: bool,
    /// `requested_by` field.
    pub requested_by: String,
    /// `decided_by` field.
    pub decided_by: Option<String>,
    /// `rationale` field.
    pub rationale: Option<String>,
    /// `created_at_unix_ms` field.
    #[specta(type = f64)]
    pub created_at_unix_ms: i64,
    /// `updated_at_unix_ms` field.
    #[specta(type = f64)]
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
/// JSON-serializable DTO.
pub struct RequestApprovalBody {
    /// `card_id` field.
    pub card_id: String,
    /// `scope_token` field.
    pub scope_token: String,
    /// `scope_label` field.
    pub scope_label: String,
    /// `required` field.
    pub required: bool,
    /// `requested_by` field.
    pub requested_by: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
/// JSON-serializable DTO.
pub struct DecideApprovalBody {
    /// `decision` field.
    pub decision: String,
    /// `decided_by` field.
    pub decided_by: String,
    /// `rationale` field.
    pub rationale: Option<String>,
}
