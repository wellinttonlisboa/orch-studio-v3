//! Handler toggling `tasks.md` checkboxes.

use orch_domain::{CardId, ProjectId, SpecArtifactPath, parse_tasks_md, toggle_tasks_md_checkbox};

use super::output::ToggleCardSpecTaskOutput;
use super::query::ToggleCardSpecTaskQuery;
use crate::board::ports::BoardRepository;
use crate::sdd::ports::SpecKitStore;
use crate::shared::ports::PortError;

/// Toggles one checklist row in `tasks.md`.
pub struct ToggleCardSpecTaskHandler<'a> {
    boards: &'a dyn BoardRepository,
    specs: &'a dyn SpecKitStore,
}

impl<'a> ToggleCardSpecTaskHandler<'a> {
    /// Constructs the handler.
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository, specs: &'a dyn SpecKitStore) -> Self {
        Self { boards, specs }
    }

    /// Runs the command.
    pub async fn handle(
        &self,
        query: ToggleCardSpecTaskQuery,
    ) -> Result<ToggleCardSpecTaskOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let path =
            SpecArtifactPath::new("tasks.md").map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        let card = board
            .card(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let current = self.specs.read(&project_id, card, &path).await?;
        let updated = toggle_tasks_md_checkbox(&current, query.line_index)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.specs.write(&project_id, card, &path, &updated).await?;
        let summary = parse_tasks_md(&updated).map_err(|e| PortError::Validation(e.to_string()))?;
        Ok(ToggleCardSpecTaskOutput { content: updated, summary })
    }
}
