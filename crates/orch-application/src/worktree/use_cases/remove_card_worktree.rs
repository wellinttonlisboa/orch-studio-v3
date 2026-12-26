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
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".into()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let record = self
            .worktrees
            .find_by_card(&project_id, &card_id)
            .await?
            .ok_or_else(|| PortError::Validation("worktree.not_found".into()))?;
        let worktree_abs =
            Path::new(project.path().as_str()).join(record.path()).to_string_lossy().into_owned();
        let dirty = self.git.is_dirty(&worktree_abs).await?;
        if dirty && !query.force {
            return Err(PortError::Validation("worktree.dirty_refused_removal".into()));
        }
        let repo_root = ProjectPath::new(project.path().as_str())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.git.remove_worktree(&repo_root, record.path(), query.force).await?;
        self.worktrees.delete(&project_id, &card_id).await
    }
}

#[cfg(test)]
#[path = "remove_card_worktree_test.rs"]
mod handler_test;
