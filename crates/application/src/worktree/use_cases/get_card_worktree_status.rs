//! [`GetCardWorktreeStatusHandler`].

use std::path::Path;

use crate::board::ports::BoardRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{CardWorktreeGit, CardWorktreeSpecRepository};
use domain::{CardId, CardWorktreeStatus, CardWorktreeStatusParts, ProjectId};

/// Status of one card worktree.
pub struct GetCardWorktreeStatusQuery {
    /// Project.
    pub project_id: String,
    /// Card.
    pub card_id: String,
}

/// Status payload.
pub struct GetCardWorktreeStatusOutput {
    /// Status.
    pub status: CardWorktreeStatus,
}

/// Reads whether the worktree exists, its branch, and the diff against the base.
pub struct GetCardWorktreeStatusHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    specs: &'a dyn CardWorktreeSpecRepository,
    git: &'a dyn CardWorktreeGit,
}

impl<'a> GetCardWorktreeStatusHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        boards: &'a dyn BoardRepository,
        specs: &'a dyn CardWorktreeSpecRepository,
        git: &'a dyn CardWorktreeGit,
    ) -> Self {
        Self { projects, boards, specs, git }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: GetCardWorktreeStatusQuery,
    ) -> Result<GetCardWorktreeStatusOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let board = self.boards.load(&project_id).await?;
        let card = board.card(&card_id).ok_or_else(|| PortError::missing("card.not_found", ""))?;
        let human = card.display_id().to_owned();
        let Some(spec) = self.specs.find_by_card(&project_id, &card_id).await? else {
            return Ok(GetCardWorktreeStatusOutput {
                status: CardWorktreeStatus::missing(card_id.as_str(), human),
            });
        };
        let folder = Path::new(project.path().as_str()).join(spec.worktree_path());
        let absolute = folder.to_string_lossy().into_owned();
        if !self.git.is_worktree(&absolute).await {
            return Ok(GetCardWorktreeStatusOutput {
                status: CardWorktreeStatus::missing(card_id.as_str(), human),
            });
        }
        let dirty = self.git.is_dirty(&absolute).await?;
        let (additions, deletions) =
            self.git.line_counts(&absolute, spec.base_branch().as_str()).await.unwrap_or_default();
        Ok(GetCardWorktreeStatusOutput {
            status: CardWorktreeStatus::present(CardWorktreeStatusParts {
                card_id: card_id.as_str().to_owned(),
                human_id: human,
                branch: spec.branch_name().as_str().to_owned(),
                path: spec.worktree_path().to_owned(),
                dirty,
                additions,
                deletions,
            }),
        })
    }
}
