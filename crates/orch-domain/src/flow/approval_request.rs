//! [`ApprovalRequest`] aggregate (approval + grant state).

use super::approval_id::ApprovalId;
use super::approval_request_record::ApprovalRequestRecord;
use super::approval_scope::ApprovalScope;
use super::approval_status::ApprovalStatus;
use super::error::FlowError;
use crate::board::CardId;

/// User approval tied to a card and scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalRequest {
    id: ApprovalId,
    card_id: CardId,
    scope: ApprovalScope,
    status: ApprovalStatus,
    required: bool,
    requested_by: String,
    decided_by: Option<String>,
    rationale: Option<String>,
    created_at_unix_ms: i64,
    updated_at_unix_ms: i64,
}

impl ApprovalRequest {
    /// Opens a pending approval.
    pub fn new_pending(
        id: ApprovalId,
        card_id: CardId,
        scope: ApprovalScope,
        required: bool,
        requested_by: impl Into<String>,
        now_unix_ms: i64,
    ) -> Self {
        Self {
            id,
            card_id,
            scope,
            status: ApprovalStatus::Pending,
            required,
            requested_by: requested_by.into(),
            decided_by: None,
            rationale: None,
            created_at_unix_ms: now_unix_ms,
            updated_at_unix_ms: now_unix_ms,
        }
    }

    /// Rehydrates from persistence.
    pub fn restore(record: ApprovalRequestRecord) -> Self {
        Self {
            id: record.id,
            card_id: record.card_id,
            scope: record.scope,
            status: record.status,
            required: record.required,
            requested_by: record.requested_by,
            decided_by: record.decided_by,
            rationale: record.rationale,
            created_at_unix_ms: record.created_at_unix_ms,
            updated_at_unix_ms: record.updated_at_unix_ms,
        }
    }

    /// Stable approval id.
    #[must_use]
    pub fn id(&self) -> &ApprovalId {
        &self.id
    }

    /// Target board card id.
    #[must_use]
    pub fn card_id(&self) -> &CardId {
        &self.card_id
    }

    /// Scope token and label.
    #[must_use]
    pub fn scope(&self) -> &ApprovalScope {
        &self.scope
    }

    /// Lifecycle status.
    #[must_use]
    pub const fn status(&self) -> ApprovalStatus {
        self.status
    }

    /// Whether pending state blocks gates.
    #[must_use]
    pub const fn required(&self) -> bool {
        self.required
    }

    /// Actor that opened the request.
    #[must_use]
    pub fn requested_by(&self) -> &str {
        &self.requested_by
    }

    /// Actor that decided the request.
    #[must_use]
    pub fn decided_by(&self) -> Option<&str> {
        self.decided_by.as_deref()
    }

    /// Optional decision rationale.
    #[must_use]
    pub fn rationale(&self) -> Option<&str> {
        self.rationale.as_deref()
    }

    /// Creation timestamp (Unix ms).
    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }

    /// Last update timestamp (Unix ms).
    #[must_use]
    pub const fn updated_at_unix_ms(&self) -> i64 {
        self.updated_at_unix_ms
    }

    /// Approves a pending request.
    pub fn approve(
        &mut self,
        decided_by: impl Into<String>,
        rationale: Option<String>,
        now_unix_ms: i64,
    ) -> Result<(), FlowError> {
        if self.status != ApprovalStatus::Pending {
            return Err(FlowError::InvalidApprovalTransition {
                from: self.status.as_str(),
                to: ApprovalStatus::Approved.as_str(),
            });
        }
        self.status = ApprovalStatus::Approved;
        self.decided_by = Some(decided_by.into());
        self.rationale = rationale;
        self.updated_at_unix_ms = now_unix_ms;
        Ok(())
    }

    /// Denies a pending request.
    pub fn deny(
        &mut self,
        decided_by: impl Into<String>,
        rationale: Option<String>,
        now_unix_ms: i64,
    ) -> Result<(), FlowError> {
        if self.status != ApprovalStatus::Pending {
            return Err(FlowError::InvalidApprovalTransition {
                from: self.status.as_str(),
                to: ApprovalStatus::Denied.as_str(),
            });
        }
        self.status = ApprovalStatus::Denied;
        self.decided_by = Some(decided_by.into());
        self.rationale = rationale;
        self.updated_at_unix_ms = now_unix_ms;
        Ok(())
    }

    /// Revokes an approved grant.
    pub fn revoke(
        &mut self,
        decided_by: impl Into<String>,
        rationale: Option<String>,
        now_unix_ms: i64,
    ) -> Result<(), FlowError> {
        if self.status != ApprovalStatus::Approved {
            return Err(FlowError::InvalidApprovalTransition {
                from: self.status.as_str(),
                to: ApprovalStatus::Revoked.as_str(),
            });
        }
        self.status = ApprovalStatus::Revoked;
        self.decided_by = Some(decided_by.into());
        self.rationale = rationale;
        self.updated_at_unix_ms = now_unix_ms;
        Ok(())
    }

    /// Whether this approval blocks gate evaluation.
    #[must_use]
    pub fn blocks_gate(&self) -> bool {
        self.required && self.status == ApprovalStatus::Pending
    }
}
