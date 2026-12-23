//! [`BoardRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{Board, ProjectId};

use crate::shared::ports::PortError;

/// Persists per-project kanban boards.
#[async_trait]
pub trait BoardRepository: Send + Sync {
    /// Loads the board for `project_id`, or an empty board when missing.
    async fn load(&self, project_id: &ProjectId) -> Result<Board, PortError>;

    /// Saves the full board aggregate.
    async fn save(&self, board: &Board) -> Result<(), PortError>;
}
