//! ListWorktreesHandler use case.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{CardWorktreeGit, WorktreeMetadataRepository};
use orch_domain::{CardWorktree, ProjectId};
use std::path::Path;

/// Input for the use case.
pub struct ListWorktreesQuery {
    /// `project_id` field.
    pub project_id: String,
}

/// Worktrees registered for the project.
pub struct ListWorktreesOutput {
    /// Worktree rows including dirty flags.
    pub worktrees: Vec<CardWorktree>,
}

/// Application handler.
/// `ListWorktreesHandler` application handler.
pub struct ListWorktreesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    worktrees: &'a dyn WorktreeMetadataRepository,
    git: &'a dyn CardWorktreeGit,
}

impl<'a> ListWorktreesHandler<'a> {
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
    pub async fn handle(
        &self,
        query: ListWorktreesQuery,
    ) -> Result<ListWorktreesOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".into()))?;
        let mut worktrees = self.worktrees.list(&project_id).await?;
        for item in &mut worktrees {
            let worktree_dir =
                Path::new(project.path().as_str()).join(item.path()).to_string_lossy().into_owned();
            let head = self.git.head_commit(&worktree_dir).await?;
            let dirty = self.git.is_dirty(&worktree_dir).await?;
            item.refresh_status(head, dirty);
        }
        Ok(ListWorktreesOutput { worktrees })
    }
}
