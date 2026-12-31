//! [`ListWorktreeRemovalAsksHandler`].

use crate::shared::ports::PortError;
use crate::worktree::ports::WorktreeRemovalAskRepository;
use domain::{ProjectId, WorktreeRemovalAsk};

/// Asks of one project.
pub struct ListWorktreeRemovalAsksQuery {
    /// Project.
    pub project_id: String,
}

/// Pending asks.
pub struct ListWorktreeRemovalAsksOutput {
    /// Asks.
    pub asks: Vec<WorktreeRemovalAsk>,
}

/// Lists worktrees that wait for Keep or Remove.
pub struct ListWorktreeRemovalAsksHandler<'a> {
    asks: &'a dyn WorktreeRemovalAskRepository,
}

impl<'a> ListWorktreeRemovalAsksHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(asks: &'a dyn WorktreeRemovalAskRepository) -> Self {
        Self { asks }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: ListWorktreeRemovalAsksQuery,
    ) -> Result<ListWorktreeRemovalAsksOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        Ok(ListWorktreeRemovalAsksOutput { asks: self.asks.list(&project_id).await? })
    }
}
