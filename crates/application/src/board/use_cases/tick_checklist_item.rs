//! [`TickChecklistItemHandler`].

use domain::{CHECKLIST_PATH, CardId, ProjectId, tick_checklist};

use crate::board::ports::{BoardRepository, CardArtifactStore};
use crate::shared::ports::PortError;

/// Says that a requirement is fine, or that it is not anymore.
pub struct TickChecklistItemCommand {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Id of the question.
    pub item_id: String,
    /// Whether it is fine.
    pub checked: bool,
}

/// Only a person ticks: an agent does not approve its own work.
pub struct TickChecklistItemHandler<'a> {
    boards: &'a dyn BoardRepository,
    artifacts: &'a dyn CardArtifactStore,
}

impl<'a> TickChecklistItemHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        artifacts: &'a dyn CardArtifactStore,
    ) -> Self {
        Self { boards, artifacts }
    }

    /// Runs the use case.
    pub async fn handle(&self, command: TickChecklistItemCommand) -> Result<(), PortError> {
        let project_id = ProjectId::new(command.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(command.card_id).map_err(PortError::rejected)?;
        // Held while the file changes, so two ticks in a row do not undo each other.
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit.board_mut().card(&card_id);
        let card = card.ok_or_else(|| PortError::missing("card.not_found", ""))?;
        let text = self.artifacts.read(&project_id, card, CHECKLIST_PATH).await?;
        let text = tick_checklist(&text, &command.item_id, command.checked)
            .ok_or_else(|| PortError::missing("checklist.not_found", ""))?;
        self.artifacts.write(&project_id, card, CHECKLIST_PATH, &text).await
    }
}
