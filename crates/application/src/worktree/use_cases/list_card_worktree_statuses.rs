//! [`ListCardWorktreeStatusesHandler`].

use crate::board::ports::BoardRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{CardWorktreeGit, CardWorktreeSpecRepository};
use crate::worktree::use_cases::get_card_worktree_status::{
    GetCardWorktreeStatusHandler, GetCardWorktreeStatusQuery,
};
use domain::{CardWorktreeStatus, ProjectId};

/// Status of every card of a project.
pub struct ListCardWorktreeStatusesQuery {
    /// Project.
    pub project_id: String,
}

/// Status rows.
pub struct ListCardWorktreeStatusesOutput {
    /// One row per card.
    pub statuses: Vec<CardWorktreeStatus>,
}

/// Board chips: branch and diff of every card.
pub struct ListCardWorktreeStatusesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    specs: &'a dyn CardWorktreeSpecRepository,
    git: &'a dyn CardWorktreeGit,
}

impl<'a> ListCardWorktreeStatusesHandler<'a> {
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
        query: ListCardWorktreeStatusesQuery,
    ) -> Result<ListCardWorktreeStatusesOutput, PortError> {
        let project_id = ProjectId::new(query.project_id.clone()).map_err(PortError::rejected)?;
        let board = self.boards.load(&project_id).await?;
        let one =
            GetCardWorktreeStatusHandler::new(self.projects, self.boards, self.specs, self.git);
        let mut statuses = Vec::new();
        for card in board.cards() {
            let out = one
                .handle(GetCardWorktreeStatusQuery {
                    project_id: query.project_id.clone(),
                    card_id: card.id().as_str().to_owned(),
                })
                .await?;
            statuses.push(out.status);
        }
        Ok(ListCardWorktreeStatusesOutput { statuses })
    }
}
