//! Interactive approval wire type.

use orch_domain::InteractiveApprovalRequest;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Human gate row for an agent action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct InteractiveApprovalDto {
    /// Primary key.
    pub id: String,
    /// Optional project id.
    pub project_id: Option<String>,
    /// Agent profile slug.
    pub agent_profile_slug: String,
    /// Stage token.
    pub stage: String,
    /// Action kind token.
    pub action_kind: String,
    /// Target label.
    pub target: String,
    /// Optional command detail.
    pub command_or_detail: Option<String>,
    /// Risk rationale.
    pub risk_rationale: String,
    /// Permission ceiling mode at evaluation.
    pub permission_ceiling_mode: String,
    /// Status token.
    pub status: String,
    /// Session grant active after approval.
    pub session_grant_active: bool,
    /// Decision actor.
    pub decided_by: Option<String>,
    /// Decision rationale.
    pub decision_rationale: Option<String>,
    /// Created timestamp.
    #[specta(type = f64)]
    pub created_at_unix_ms: i64,
    /// Updated timestamp.
    #[specta(type = f64)]
    pub updated_at_unix_ms: i64,
}

impl From<InteractiveApprovalRequest> for InteractiveApprovalDto {
    fn from(value: InteractiveApprovalRequest) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            project_id: value.project_id().map(|id| id.as_str().to_owned()),
            agent_profile_slug: value.agent_profile_slug().as_str().to_owned(),
            stage: value.stage().as_str().to_owned(),
            action_kind: value.action_kind().as_str().to_owned(),
            target: value.target().to_owned(),
            command_or_detail: value.command_or_detail().map(str::to_owned),
            risk_rationale: value.risk_rationale().to_owned(),
            permission_ceiling_mode: value.permission_ceiling_mode().as_str().to_owned(),
            status: value.status().as_str().to_owned(),
            session_grant_active: value.session_grant_active(),
            decided_by: value.decided_by().map(str::to_owned),
            decision_rationale: value.decision_rationale().map(str::to_owned),
            created_at_unix_ms: value.created_at_unix_ms(),
            updated_at_unix_ms: value.updated_at_unix_ms(),
        }
    }
}

impl From<&InteractiveApprovalRequest> for InteractiveApprovalDto {
    fn from(value: &InteractiveApprovalRequest) -> Self {
        Self::from(value.clone())
    }
}
