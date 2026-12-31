//! CreateCardWorktreeHandler use case.

use crate::board::ports::BoardRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{CardWorktreeGit, WorktreeMetadataRepository};
use domain::{CardId, CardWorktree, ProjectId, ProjectPath};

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
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let board = self.boards.load(&project_id).await?;
        if board.card(&card_id).is_none() {
            return Err(PortError::missing("card.not_found", ""));
        }
        if self.worktrees.find_by_card(&project_id, &card_id).await?.is_some() {
            return Err(PortError::invalid("worktree.already_exists", ""));
        }
        let board_card =
            board.card(&card_id).ok_or_else(|| PortError::missing("card.not_found", ""))?;
        let branch = board_card.human_id().map_or_else(
            || format!("card/{}", card_id.as_str()),
            |human| format!("card/{}-card", human.slug()),
        );
        let relative = board_card.human_id().map_or_else(
            || domain::legacy_card_worktree_relative_path(&card_id),
            domain::card_worktree_relative_path,
        );
        let repo_root = ProjectPath::new(project.path().as_str()).map_err(PortError::rejected)?;
        let head = self.git.add_worktree(&repo_root, &relative, &branch).await?;
        let absolute = std::path::Path::new(project.path().as_str())
            .join(&relative)
            .to_string_lossy()
            .into_owned();
        let dirty = self.git.is_dirty(&absolute).await?;
        let worktree = CardWorktree::new(card_id, branch, relative, head, dirty)
            .map_err(PortError::rejected)?;
        self.worktrees.save(&project_id, &worktree).await?;
        Ok(CreateCardWorktreeOutput { worktree })
    }
}
