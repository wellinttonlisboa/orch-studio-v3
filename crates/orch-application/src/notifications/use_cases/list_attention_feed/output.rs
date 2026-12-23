use orch_domain::AttentionItem;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListAttentionFeedOutput {
    pub items: Vec<AttentionItem>,
}
