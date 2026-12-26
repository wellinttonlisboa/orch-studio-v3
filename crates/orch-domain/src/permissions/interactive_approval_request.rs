//! [`InteractiveApprovalRequest`] aggregate for layer-2 permission gates.

use crate::agent_profile::StageBinding;
use crate::{AgentProfileSlug, ProjectId};

use super::error::PermissionsError;
use super::interactive_approval_decision::InteractiveApprovalDecision;
use super::interactive_approval_id::InteractiveApprovalId;
use super::interactive_approval_record::InteractiveApprovalRecord;
use super::interactive_approval_status::InteractiveApprovalStatus;
use super::permission_mode::PermissionMode;
use super::requested_action::{RequestedAction, RequestedActionKind};

/// Human approval gate for an agent action that exceeds autonomous ceiling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InteractiveApprovalRequest {
    id: InteractiveApprovalId,
    project_id: Option<ProjectId>,
    agent_profile_slug: AgentProfileSlug,
    stage: StageBinding,
    action_kind: RequestedActionKind,
    target: String,
    command_or_detail: Option<String>,
    risk_rationale: String,
    permission_ceiling_mode: PermissionMode,
    status: InteractiveApprovalStatus,
    session_grant_active: bool,
    decided_by: Option<String>,
    decision_rationale: Option<String>,
    created_at_unix_ms: i64,
    updated_at_unix_ms: i64,
}

impl InteractiveApprovalRequest {
    /// Opens a pending interactive approval.
    #[must_use]
    pub fn new_pending(
        id: InteractiveApprovalId,
        project_id: Option<ProjectId>,
        agent_profile_slug: AgentProfileSlug,
        stage: StageBinding,
        action: &RequestedAction,
        permission_ceiling_mode: PermissionMode,
        now_unix_ms: i64,
    ) -> Self {
        Self {
            id,
            project_id,
            agent_profile_slug,
            stage,
            action_kind: action.kind(),
            target: action.target().to_owned(),
            command_or_detail: action.command_or_detail().map(str::to_owned),
            risk_rationale: action.risk_rationale().to_owned(),
            permission_ceiling_mode,
            status: InteractiveApprovalStatus::Pending,
            session_grant_active: false,
            decided_by: None,
            decision_rationale: None,
            created_at_unix_ms: now_unix_ms,
            updated_at_unix_ms: now_unix_ms,
        }
    }

    /// Rehydrates from persistence.
    #[must_use]
    pub fn restore(record: InteractiveApprovalRecord) -> Self {
        Self {
            id: record.id,
            project_id: record.project_id,
            agent_profile_slug: record.agent_profile_slug,
            stage: record.stage,
            action_kind: record.action_kind,
            target: record.target,
            command_or_detail: record.command_or_detail,
            risk_rationale: record.risk_rationale,
            permission_ceiling_mode: record.permission_ceiling_mode,
            status: record.status,
            session_grant_active: record.session_grant_active,
            decided_by: record.decided_by,
            decision_rationale: record.decision_rationale,
            created_at_unix_ms: record.created_at_unix_ms,
            updated_at_unix_ms: record.updated_at_unix_ms,
        }
    }

    /// Serializes to a persistence record.
    #[must_use]
    pub fn to_record(&self) -> InteractiveApprovalRecord {
        InteractiveApprovalRecord {
            id: self.id.clone(),
            project_id: self.project_id.clone(),
            agent_profile_slug: self.agent_profile_slug.clone(),
            stage: self.stage,
            action_kind: self.action_kind,
            target: self.target.clone(),
            command_or_detail: self.command_or_detail.clone(),
            risk_rationale: self.risk_rationale.clone(),
            permission_ceiling_mode: self.permission_ceiling_mode,
            status: self.status,
            session_grant_active: self.session_grant_active,
            decided_by: self.decided_by.clone(),
            decision_rationale: self.decision_rationale.clone(),
            created_at_unix_ms: self.created_at_unix_ms,
            updated_at_unix_ms: self.updated_at_unix_ms,
        }
    }

    /// Applies a human decision while pending.
    pub fn decide(
        &mut self,
        decision: InteractiveApprovalDecision,
        decided_by: impl Into<String>,
        rationale: Option<String>,
        now_unix_ms: i64,
    ) -> Result<(), PermissionsError> {
        if self.status != InteractiveApprovalStatus::Pending {
            return Err(PermissionsError::NotPending);
        }
        self.decided_by = Some(decided_by.into());
        self.decision_rationale = rationale;
        self.updated_at_unix_ms = now_unix_ms;
        match decision {
            InteractiveApprovalDecision::ApproveOnce => {
                self.status = InteractiveApprovalStatus::Approved;
                self.session_grant_active = false;
            }
            InteractiveApprovalDecision::ApproveForSession => {
                self.status = InteractiveApprovalStatus::Approved;
                self.session_grant_active = true;
            }
            InteractiveApprovalDecision::Deny => {
                self.status = InteractiveApprovalStatus::Denied;
                self.session_grant_active = false;
            }
        }
        Ok(())
    }

    /// Marks as expired.
    pub fn mark_expired(&mut self, now_unix_ms: i64) -> Result<(), PermissionsError> {
        if self.status != InteractiveApprovalStatus::Pending {
            return Err(PermissionsError::NotPending);
        }
        self.status = InteractiveApprovalStatus::Expired;
        self.updated_at_unix_ms = now_unix_ms;
        Ok(())
    }

    /// Primary key.
    #[must_use]
    pub fn id(&self) -> &InteractiveApprovalId {
        &self.id
    }

    /// Optional project scope.
    #[must_use]
    pub fn project_id(&self) -> Option<&ProjectId> {
        self.project_id.as_ref()
    }

    /// Agent profile slug.
    #[must_use]
    pub fn agent_profile_slug(&self) -> &AgentProfileSlug {
        &self.agent_profile_slug
    }

    /// Stage at request time.
    #[must_use]
    pub const fn stage(&self) -> StageBinding {
        self.stage
    }

    /// Action kind.
    #[must_use]
    pub const fn action_kind(&self) -> RequestedActionKind {
        self.action_kind
    }

    /// Target label.
    #[must_use]
    pub fn target(&self) -> &str {
        &self.target
    }

    /// Optional command detail.
    #[must_use]
    pub fn command_or_detail(&self) -> Option<&str> {
        self.command_or_detail.as_deref()
    }

    /// Risk rationale copy.
    #[must_use]
    pub fn risk_rationale(&self) -> &str {
        &self.risk_rationale
    }

    /// Profile ceiling at evaluation.
    #[must_use]
    pub const fn permission_ceiling_mode(&self) -> PermissionMode {
        self.permission_ceiling_mode
    }

    /// Current status.
    #[must_use]
    pub const fn status(&self) -> InteractiveApprovalStatus {
        self.status
    }

    /// Whether session grant is active after approval.
    #[must_use]
    pub const fn session_grant_active(&self) -> bool {
        self.session_grant_active
    }

    /// Decision actor.
    #[must_use]
    pub fn decided_by(&self) -> Option<&str> {
        self.decided_by.as_deref()
    }

    /// Decision rationale.
    #[must_use]
    pub fn decision_rationale(&self) -> Option<&str> {
        self.decision_rationale.as_deref()
    }

    /// Created timestamp.
    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }

    /// Updated timestamp.
    #[must_use]
    pub const fn updated_at_unix_ms(&self) -> i64 {
        self.updated_at_unix_ms
    }
}
