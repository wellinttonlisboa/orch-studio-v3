//! [`SpecChecksStore`] outbound port.

use async_trait::async_trait;
use domain::{Card, ProjectId, SpecChecks};

use crate::shared::ports::PortError;

/// Keeps what the checks of a card found, beside its documents.
#[async_trait]
pub trait SpecChecksStore: Send + Sync {
    /// Without any check, nothing was found.
    async fn load(&self, project_id: &ProjectId, card: &Card) -> Result<SpecChecks, PortError>;

    /// Replaces them.
    async fn save(
        &self,
        project_id: &ProjectId,
        card: &Card,
        checks: &SpecChecks,
    ) -> Result<(), PortError>;
}
