//! [`AcknowledgeAttentionItemHandler`].

use orch_domain::AttentionItemId;

use super::output::AcknowledgeAttentionItemOutput;
use super::query::AcknowledgeAttentionItemQuery;
use crate::notifications::ports::AttentionAcknowledgementRepository;
use crate::shared::ports::{Clock, PortError};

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
