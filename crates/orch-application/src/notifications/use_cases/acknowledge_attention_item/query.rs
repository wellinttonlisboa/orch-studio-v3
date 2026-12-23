//! [`AcknowledgeAttentionItemQuery`].

/// Input for acknowledging an attention feed row.
#[derive(Debug, Clone)]
pub struct AcknowledgeAttentionItemQuery {
    /// Attention item id to dismiss.
    pub item_id: String,
}
