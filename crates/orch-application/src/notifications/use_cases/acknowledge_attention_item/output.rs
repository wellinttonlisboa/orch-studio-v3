//! [`AcknowledgeAttentionItemOutput`].

use orch_domain::AttentionItemId;

/// Result of acknowledging an attention item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcknowledgeAttentionItemOutput {
    /// Stable feed row id.
    pub item_id: AttentionItemId,
    /// Acknowledgement instant (Unix ms).
    pub acknowledged_at_unix_ms: i64,
}
