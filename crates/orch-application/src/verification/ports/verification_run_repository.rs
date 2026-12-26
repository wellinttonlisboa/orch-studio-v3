//! [`VerificationRunRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{CardId, CardJourneyStep, ProjectId, VerificationRun};

use crate::shared::ports::PortError;

/// Persisted verification gate run timelines.
#[async_trait]
pub trait VerificationRunRepository: Send + Sync {
    /// Appends or replaces a run snapshot.
    async fn save(&self, project_id: &ProjectId, run: &VerificationRun) -> Result<(), PortError>;

    /// Lists runs for a card, newest first.
    async fn list_for_card(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
        stage: Option<CardJourneyStep>,
    ) -> Result<Vec<VerificationRun>, PortError>;
}
