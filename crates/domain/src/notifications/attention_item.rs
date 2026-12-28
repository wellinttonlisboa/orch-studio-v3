//! [`AttentionItem`] row in the cross-project attention feed.

use super::attention_item_id::AttentionItemId;
use super::attention_item_params::AttentionItemParams;
use super::attention_kind::AttentionKind;
use super::attention_severity::AttentionSeverity;
use super::attention_target::AttentionTarget;
use super::error::NotificationError;
use crate::board::CardId;
use crate::project::ProjectId;

/// Actionable item surfaced to the operator (may be acknowledged without resolving root cause).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttentionItem {
    id: AttentionItemId,
    project_id: ProjectId,
    card_id: Option<CardId>,
    subject_id: Option<String>,
    kind: AttentionKind,
    severity: AttentionSeverity,
    target: AttentionTarget,
    title: String,
    created_at_unix_ms: i64,
    acknowledged_at_unix_ms: Option<i64>,
}

impl AttentionItem {
    /// Constructs a feed row.
    pub fn from_params(params: AttentionItemParams) -> Result<Self, NotificationError> {
        if params.title.trim().is_empty() {
            return Err(NotificationError::InvalidAttentionTitle(params.title));
        }
        Ok(Self {
            id: params.id,
            project_id: params.project_id,
            card_id: params.card_id,
            subject_id: params.subject_id,
            kind: params.kind,
            severity: params.severity,
            target: params.target,
            title: params.title,
            created_at_unix_ms: params.created_at_unix_ms,
            acknowledged_at_unix_ms: params.acknowledged_at_unix_ms,
        })
    }

    /// Stable attention id.
    #[must_use]
    pub fn id(&self) -> &AttentionItemId {
        &self.id
    }

    /// Owning project.
    #[must_use]
    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }

    /// Related card when applicable.
    #[must_use]
    pub fn card_id(&self) -> Option<&CardId> {
        self.card_id.as_ref()
    }

    /// Id of the question, approval, gate, or run that waits, when it is one of these.
    #[must_use]
    pub fn subject_id(&self) -> Option<&str> {
        self.subject_id.as_deref()
    }

    /// Attention category.
    #[must_use]
    pub const fn kind(&self) -> AttentionKind {
        self.kind
    }

    /// Relative urgency.
    #[must_use]
    pub const fn severity(&self) -> AttentionSeverity {
        self.severity
    }

    /// Deep link for the desktop shell.
    #[must_use]
    pub fn target(&self) -> &AttentionTarget {
        &self.target
    }

    /// Short title for UI and push copy.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// When the underlying condition was detected (Unix ms).
    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }

    /// When the user dismissed the feed row (Unix ms).
    #[must_use]
    pub const fn acknowledged_at_unix_ms(&self) -> Option<i64> {
        self.acknowledged_at_unix_ms
    }

    /// Marks the item acknowledged.
    pub fn acknowledge(&mut self, now_unix_ms: i64) {
        self.acknowledged_at_unix_ms = Some(now_unix_ms);
    }
}
