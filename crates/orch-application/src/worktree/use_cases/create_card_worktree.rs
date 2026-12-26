//! CreateCardWorktreeHandler use case.

use crate::board::ports::BoardRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{CardWorktreeGit, WorktreeMetadataRepository};
use orch_domain::{CardId, CardWorktree, ProjectId, ProjectPath};

/// Input for [`CreateCardWorktreeHandler`].
pub struct CreateCardWorktreeQuery {
    /// Registered project id.
    pub project_id: String,
    /// Board card receiving the worktree.
    pub card_id: String,
}

/// Created card worktree metadata.
pub struct CreateCardWorktreeOutput {
    /// Persisted worktree record.
    pub worktree: CardWorktree,
}

/// Application handler.
/// `CreateCardWorktreeHandler` application handler.
pub struct CreateCardWorktreeHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    worktrees: &'a dyn WorktreeMetadataRepository,
    git: &'a dyn CardWorktreeGit,
}

impl<'a> CreateCardWorktreeHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        boards: &'a dyn BoardRepository,
        worktrees: &'a dyn WorktreeMetadataRepository,
        git: &'a dyn CardWorktreeGit,
    ) -> Self {
        Self { projects, boards, worktrees, git }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: CreateCardWorktreeQuery,
    ) -> Result<CreateCardWorktreeOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".into()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        if board.card(&card_id).is_none() {
            return Err(PortError::Validation("card not found".into()));
        }
        if self.worktrees.find_by_card(&project_id, &card_id).await?.is_some() {
            return Err(PortError::Validation("worktree.already_exists".into()));
        }
        let branch = format!("orch/card-{}", card_id.as_str());
        let relative = format!(".orch-v3/worktrees/{}", card_id.as_str());
        let repo_root = ProjectPath::new(project.path().as_str())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let head = self.git.add_worktree(&repo_root, &relative, &branch).await?;
        let absolute = std::path::Path::new(project.path().as_str())
            .join(&relative)
            .to_string_lossy()
            .into_owned();
        let dirty = self.git.is_dirty(&absolute).await?;
        let worktree = CardWorktree::new(card_id, branch, relative, head, dirty)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.worktrees.save(&project_id, &worktree).await?;
        Ok(CreateCardWorktreeOutput { worktree })
    }
}
