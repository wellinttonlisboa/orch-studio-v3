//! [`GetCardReviewReportHandler`].

use orch_domain::{CardId, HumanGate, ProjectId};

use super::output::GetCardReviewReportOutput;
use super::query::GetCardReviewReportQuery;
use crate::board::ports::{BoardRepository, CardArtifactStore, CardReviewReportStore};
use crate::shared::ports::PortError;

/// Returns the guided review aggregate for a card.
pub struct GetCardReviewReportHandler<'a> {
    boards: &'a dyn BoardRepository,
    artifacts: &'a dyn CardArtifactStore,
    reports: &'a dyn CardReviewReportStore,
}

impl<'a> GetCardReviewReportHandler<'a> {
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        artifacts: &'a dyn CardArtifactStore,
        reports: &'a dyn CardReviewReportStore,
    ) -> Self {
        Self { boards, artifacts, reports }
    }

    pub async fn handle(
        &self,
        query: GetCardReviewReportQuery,
    ) -> Result<GetCardReviewReportOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        let card = board
            .card(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let presence = self.artifacts.presence(&project_id, card).await?;
        let report = self.reports.load(&project_id, card).await?;
        let gate4_approved = card.approved_gates().is_approved(HumanGate::Verdict);
        Ok(GetCardReviewReportOutput {
            report,
            has_review_markdown: presence.review_md,
            gate4_approved,
        })
    }
}
