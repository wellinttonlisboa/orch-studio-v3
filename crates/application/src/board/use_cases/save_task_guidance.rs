//! [`SaveTaskGuidanceHandler`].

use crate::board::ports::{BoardRepository, CardArtifactStore};
use crate::shared::ports::PortError;
use domain::{CardId, ProjectId, TaskPromptDocuments, compose_task_prompts};

/// Writes something for the agent to have in mind in one task.
#[derive(Debug, Clone)]
pub struct SaveTaskGuidanceCommand {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Id of the task.
    pub task_id: String,
    /// Blank for nothing.
    pub text: String,
}

/// Keeps the guidance beside the documents of the card, so that it stays when they change.
pub struct SaveTaskGuidanceHandler<'a> {
    boards: &'a dyn BoardRepository,
    artifacts: &'a dyn CardArtifactStore,
}

impl<'a> SaveTaskGuidanceHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        artifacts: &'a dyn CardArtifactStore,
    ) -> Self {
        Self { boards, artifacts }
    }

    /// Runs the use case.
    pub async fn handle(&self, command: SaveTaskGuidanceCommand) -> Result<(), PortError> {
        let project_id = ProjectId::new(command.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(command.card_id).map_err(PortError::rejected)?;
        let board = self.boards.load(&project_id).await?;
        let card = board.card(&card_id).ok_or_else(|| PortError::missing("card.not_found", ""))?;
        let tasks = self.artifacts.read(&project_id, card, "tasks.md").await?;
        let documents = TaskPromptDocuments { tasks: &tasks, ..TaskPromptDocuments::default() };
        let known = compose_task_prompts(documents).map_err(PortError::rejected)?;
        // The id becomes the name of a file, so only one that the card has is good.
        let task = known.iter().find(|own| own.id == command.task_id);
        let task = task.ok_or_else(|| PortError::missing("task.not_found", ""))?;
        self.artifacts.write(&project_id, card, &task.guidance_path(), command.text.trim()).await
    }
}
