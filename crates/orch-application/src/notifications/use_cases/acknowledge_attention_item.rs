//! [`AcknowledgeAttentionItemHandler`].

use crate::notifications::ports::AttentionAcknowledgementRepository;
use crate::shared::ports::{Clock, PortError};
use orch_domain::AttentionItemId;

/// Input for acknowledging an attention feed row.
#[derive(Debug, Clone)]
pub struct AcknowledgeAttentionItemQuery {
    /// Attention item id to dismiss.
    pub item_id: String,
}

/// Result of acknowledging an attention item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcknowledgeAttentionItemOutput {
    /// Stable feed row id.
    pub item_id: AttentionItemId,
    /// Acknowledgement instant (Unix ms).
    pub acknowledged_at_unix_ms: i64,
}

/// Persists an acknowledgement for one attention item.
pub struct AcknowledgeAttentionItemHandler<'a> {
    acknowledgements: &'a dyn AttentionAcknowledgementRepository,
    clock: &'a dyn Clock,
}

impl<'a> AcknowledgeAttentionItemHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        acknowledgements: &'a dyn AttentionAcknowledgementRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { acknowledgements, clock }
    }

    /// Records the acknowledgement timestamp.
    pub async fn handle(
        &self,
        query: AcknowledgeAttentionItemQuery,
    ) -> Result<AcknowledgeAttentionItemOutput, PortError> {
        let item_id = AttentionItemId::new(query.item_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
        self.acknowledgements.acknowledge(&item_id, now).await?;
        Ok(AcknowledgeAttentionItemOutput { item_id, acknowledged_at_unix_ms: now })
    }
}
