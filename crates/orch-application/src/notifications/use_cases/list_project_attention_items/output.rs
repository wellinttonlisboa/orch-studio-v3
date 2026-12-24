//! [`ListProjectAttentionItemsOutput`].

use orch_domain::AttentionItem;

/// Attention items for one project.
pub struct ListProjectAttentionItemsOutput {
    /// Sorted attention items (severity, recency).
    pub items: Vec<AttentionItem>,
}
