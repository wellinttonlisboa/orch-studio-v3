//! Persistence snapshot for [`super::ApprovalRequest`].

use super::approval_id::ApprovalId;
use super::approval_scope::ApprovalScope;
use super::approval_status::ApprovalStatus;
use crate::board::CardId;

/// Field bundle for rehydrating an approval from storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalRequestRecord {
    /// Stable approval id.
    pub id: ApprovalId,
    /// Target board card id.
    pub card_id: CardId,
    /// Scope token and human label.
    pub scope: ApprovalScope,
    /// Current lifecycle status.
    pub status: ApprovalStatus,
    /// Whether pending state blocks gates.
    pub required: bool,
    /// Actor that opened the request.
    pub requested_by: String,
    /// Actor that approved/denied/revoked.
    pub decided_by: Option<String>,
    /// Optional decision rationale.
    pub rationale: Option<String>,
    /// Creation timestamp (Unix ms).
    pub created_at_unix_ms: i64,
    /// Last update timestamp (Unix ms).
    pub updated_at_unix_ms: i64,
}
