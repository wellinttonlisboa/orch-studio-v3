//! Persisted acknowledgements for attention feed rows.

use orch_domain::AttentionItemId;

use crate::shared::ports::PortError;

/// Stores user dismissals for attention feed rows.
#[async_trait::async_trait]
pub trait AttentionAcknowledgementRepository: Send + Sync {
    /// Unix ms when the item was acknowledged, if ever.
    async fn acknowledged_at(&self, item_id: &AttentionItemId) -> Result<Option<i64>, PortError>;

    /// Records an acknowledgement timestamp.
    async fn acknowledge(
        &self,
        item_id: &AttentionItemId,
        acknowledged_at_unix_ms: i64,
    ) -> Result<(), PortError>;
}
