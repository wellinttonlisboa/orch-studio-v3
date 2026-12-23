use orch_domain::{CardId, ProjectId, ProjectPath};

use super::query::RemoveCardWorktreeQuery;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{CardWorktreeGit, WorktreeMetadataRepository};

pub struct RemoveCardWorktreeHandler<'a> {
    projects: &'a dyn ProjectRepository,
    worktrees: &'a dyn WorktreeMetadataRepository,
    git: &'a dyn CardWorktreeGit,
}

impl<'a> RemoveCardWorktreeHandler<'a> {
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        worktrees: &'a dyn WorktreeMetadataRepository,
        git: &'a dyn CardWorktreeGit,
    ) -> Self {
        Self { projects, worktrees, git }
    }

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
        let dirty = self.git.is_dirty(record.path()).await?;
        if dirty && !query.force {
            return Err(PortError::Validation("worktree.dirty_refused_removal".into()));
        }
        let repo_root = ProjectPath::new(project.path().as_str())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.git.remove_worktree(&repo_root, record.path(), query.force).await?;
        self.worktrees.delete(&project_id, &card_id).await
    }
}
