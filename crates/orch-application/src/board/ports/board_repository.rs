//! [`BoardRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{Board, ProjectId};

use super::board_edit::BoardEdit;
use crate::shared::ports::PortError;

/// Persists per-project kanban boards.
///
/// There is no plain `save`: every change goes through [`BoardRepository::edit`], so two writers
/// cannot overwrite each other.
#[async_trait]
pub trait BoardRepository: Send + Sync {
    /// Loads the board for `project_id`, or an empty board when missing.
    async fn load(&self, project_id: &ProjectId) -> Result<Board, PortError>;

    /// Waits for other edits of the same board, in this process or another, and begins a new one.
    /// Beginning a second edit while holding the first can only time out.
    async fn edit(&self, project_id: &ProjectId) -> Result<Box<dyn BoardEdit>, PortError>;
}
