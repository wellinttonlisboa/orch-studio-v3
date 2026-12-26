//! Persistence record for [`super::interactive_approval_request::InteractiveApprovalRequest`].

use crate::agent_profile::StageBinding;
use crate::{AgentProfileSlug, ProjectId};

use super::interactive_approval_id::InteractiveApprovalId;
use super::interactive_approval_status::InteractiveApprovalStatus;
use super::requested_action::RequestedActionKind;

/// Flat rehydration shape for interactive approvals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InteractiveApprovalRecord {
    /// Primary key.
    pub id: InteractiveApprovalId,
    /// Optional project scope (`None` = global context).
    pub project_id: Option<ProjectId>,
    /// Agent profile slug that initiated the action.
    pub agent_profile_slug: AgentProfileSlug,
    /// Workflow stage at request time.
    pub stage: StageBinding,
    /// Requested action kind.
    pub action_kind: RequestedActionKind,
    /// Primary target string.
    pub target: String,
    /// Optional command/detail.
    pub command_or_detail: Option<String>,
    /// Risk explanation.
    pub risk_rationale: String,
    /// Profile permission mode at evaluation time.
    pub permission_ceiling_mode: super::permission_mode::PermissionMode,
    /// Status.
    pub status: InteractiveApprovalStatus,
    /// Session grant active when approved for session.
    pub session_grant_active: bool,
    /// Decided by (user label).
    pub decided_by: Option<String>,
    /// Decision rationale.
    pub decision_rationale: Option<String>,
    /// Created at unix ms.
    pub created_at_unix_ms: i64,
    /// Updated at unix ms.
    pub updated_at_unix_ms: i64,
}
