//! Handler toggling `tasks.md` checkboxes.

use crate::board::ports::BoardRepository;
use crate::sdd::ports::SpecKitStore;
use crate::shared::ports::PortError;
use orch_domain::{
    CardId, ProjectId, SpecArtifactPath, TasksMdSummary, parse_tasks_md, toggle_tasks_md_checkbox,
};

/// Toggles a task row by source line index.
pub struct ToggleCardSpecTaskQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Zero-based line index in `tasks.md`.
    pub line_index: u32,
}

/// Updated tasks.md summary.
pub struct ToggleCardSpecTaskOutput {
    /// New file body.
    pub content: String,
    /// Parsed summary after toggle.
    pub summary: TasksMdSummary,
}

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
