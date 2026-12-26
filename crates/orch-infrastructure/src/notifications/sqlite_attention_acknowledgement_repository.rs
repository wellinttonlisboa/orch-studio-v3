//! [`SqliteAttentionAcknowledgementRepository`].

use orch_application::notifications::ports::AttentionAcknowledgementRepository;
use orch_application::shared::ports::PortError;
use orch_domain::AttentionItemId;

use crate::shared::database::{Database, Records};

/// When each attention item was acknowledged.
pub struct SqliteAttentionAcknowledgementRepository {
    acknowledged: Records<i64>,
}

impl SqliteAttentionAcknowledgementRepository {
    /// Works on the database of this machine.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { acknowledged: Records::new(database, "attention_ack") }
    }
}

#[async_trait::async_trait]
impl AttentionAcknowledgementRepository for SqliteAttentionAcknowledgementRepository {
    async fn acknowledged_at(&self, item_id: &AttentionItemId) -> Result<Option<i64>, PortError> {
        self.acknowledged.find("", item_id.as_str()).await
    }

    async fn acknowledge(
        &self,
        item_id: &AttentionItemId,
        acknowledged_at_unix_ms: i64,
    ) -> Result<(), PortError> {
        self.acknowledged.save("", item_id.as_str(), &acknowledged_at_unix_ms).await
    }
}
