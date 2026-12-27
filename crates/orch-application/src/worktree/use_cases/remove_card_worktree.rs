//! RemoveCardWorktreeHandler use case.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{CardWorktreeGit, WorktreeMetadataRepository};
use orch_domain::{CardId, ProjectId, ProjectPath};
use std::path::Path;

/// Input for the use case.
pub struct RemoveCardWorktreeQuery {
    /// `project_id` field.
    pub project_id: String,
    /// `card_id` field.
    pub card_id: String,
    /// `force` field.
    pub force: bool,
}

/// Application handler.
/// `RemoveCardWorktreeHandler` application handler.
pub struct RemoveCardWorktreeHandler<'a> {
    projects: &'a dyn ProjectRepository,
    worktrees: &'a dyn WorktreeMetadataRepository,
    git: &'a dyn CardWorktreeGit,
}

impl<'a> RemoveCardWorktreeHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        worktrees: &'a dyn WorktreeMetadataRepository,
        git: &'a dyn CardWorktreeGit,
    ) -> Self {
        Self { projects, worktrees, git }
    }

    /// Runs the use case.
    pub async fn handle(&self, query: RemoveCardWorktreeQuery) -> Result<(), PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let record = self
            .worktrees
            .find_by_card(&project_id, &card_id)
            .await?
            .ok_or_else(|| PortError::missing("worktree.not_found", ""))?;
        let worktree_abs =
            Path::new(project.path().as_str()).join(record.path()).to_string_lossy().into_owned();
        let dirty = self.git.is_dirty(&worktree_abs).await?;
        if dirty && !query.force {
            return Err(PortError::invalid("worktree.has_changes", ""));
        }
        let repo_root = ProjectPath::new(project.path().as_str()).map_err(PortError::rejected)?;
        self.git.remove_worktree(&repo_root, record.path(), query.force).await?;
        self.worktrees.delete(&project_id, &card_id).await
    }
}

#[cfg(test)]
#[path = "remove_card_worktree_test.rs"]
mod handler_test;
