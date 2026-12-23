//! [`ListAttentionFeedOutput`].

use orch_domain::AttentionItem;

/// Aggregated attention feed rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListAttentionFeedOutput {
    /// Items sorted by creation time.
    pub items: Vec<AttentionItem>,
}
