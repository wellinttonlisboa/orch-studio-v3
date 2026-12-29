//! [`GetCardChecksHandler`].

use domain::{CHECKLIST_PATH, CardId, ChecklistItem, ProjectId, SpecChecks, parse_checklist};

use crate::board::ports::{BoardRepository, CardArtifactStore, SpecChecksStore};
use crate::shared::ports::PortError;

/// Asks what the checks of a card found.
pub struct GetCardChecksQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
}

/// The checks of a card.
pub struct GetCardChecksOutput {
    /// Questions about the requirements. Empty before an agent wrote them.
    pub checklist: Vec<ChecklistItem>,
    /// What an agent found in the documents and in the code.
    pub checks: SpecChecks,
}

/// Reads the checks of a card.
pub struct GetCardChecksHandler<'a> {
    boards: &'a dyn BoardRepository,
    artifacts: &'a dyn CardArtifactStore,
    checks: &'a dyn SpecChecksStore,
}

impl<'a> GetCardChecksHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        artifacts: &'a dyn CardArtifactStore,
        checks: &'a dyn SpecChecksStore,
    ) -> Self {
        Self { boards, artifacts, checks }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: GetCardChecksQuery,
    ) -> Result<GetCardChecksOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let board = self.boards.load(&project_id).await?;
        let card = board.card(&card_id).ok_or_else(|| PortError::missing("card.not_found", ""))?;
        let checklist = self.artifacts.read(&project_id, card, CHECKLIST_PATH).await?;
        Ok(GetCardChecksOutput {
            checklist: parse_checklist(&checklist),
            checks: self.checks.load(&project_id, card).await?,
        })
    }
}
