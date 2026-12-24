//! Outbound port to scaffold card spec artifacts on disk.

use async_trait::async_trait;
use orch_domain::{Card, ProjectId};

use crate::shared::ports::PortError;

/// Creates initial spec files under `.orch-v3/specs/<card_id>/`.
#[async_trait]
pub trait CardSpecScaffolder: Send + Sync {
    /// Writes the starter `spec.md` for a new card.
    async fn scaffold_new_card(&self, project_id: &ProjectId, card: &Card)
    -> Result<(), PortError>;
}
