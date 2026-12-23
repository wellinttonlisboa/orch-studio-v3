use orch_domain::AttentionItemId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcknowledgeAttentionItemOutput {
    pub item_id: AttentionItemId,
    pub acknowledged_at_unix_ms: i64,
}
