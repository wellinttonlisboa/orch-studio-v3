//! [`AttentionItemParams`] construction input.

use super::attention_item_id::AttentionItemId;
use super::attention_kind::AttentionKind;
use super::attention_severity::AttentionSeverity;
use super::attention_target::AttentionTarget;
use crate::board::CardId;
use crate::project::ProjectId;

/// Inputs for constructing an [`super::AttentionItem`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttentionItemParams {
    /// Stable row id.
    pub id: AttentionItemId,
    /// Owning project.
    pub project_id: ProjectId,
    /// Related card when applicable.
    pub card_id: Option<CardId>,
    /// Id of the question, approval, gate, or run that waits, when it is one of these.
    pub subject_id: Option<String>,
    /// Attention category.
    pub kind: AttentionKind,
    /// Relative urgency.
    pub severity: AttentionSeverity,
    /// Navigation target.
    pub target: AttentionTarget,
    /// Short title.
    pub title: String,
    /// Created at (Unix ms).
    pub created_at_unix_ms: i64,
    /// Acknowledged at (Unix ms).
    pub acknowledged_at_unix_ms: Option<i64>,
}
