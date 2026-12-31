//! [`DetectMergedCardWorktreesHandler`] — asks when a card branch is already in the base.

use crate::activity::ports::ActivitySink;
use crate::board::ports::BoardRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{
    CardWorktreeGit, CardWorktreeSpecRepository, WorktreeRemovalAskRepository,
};
use crate::worktree::use_cases::ask_remove_card_worktree::{
    AskRemoveCardWorktreeHandler, AskRemoveCardWorktreeQuery,
};
use domain::{CardStage, ProjectId, ProjectPath};

/// Project to scan.
pub struct DetectMergedCardWorktreesQuery {
    /// Project.
    pub project_id: String,
}

/// For each card whose branch is in the base, or that is Done, records a removal ask.
pub struct DetectMergedCardWorktreesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    specs: &'a dyn CardWorktreeSpecRepository,
    git: &'a dyn CardWorktreeGit,
    asks: &'a dyn WorktreeRemovalAskRepository,
    activity: &'a dyn ActivitySink,
}

impl<'a> DetectMergedCardWorktreesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        boards: &'a dyn BoardRepository,
        specs: &'a dyn CardWorktreeSpecRepository,
        git: &'a dyn CardWorktreeGit,
        asks: &'a dyn WorktreeRemovalAskRepository,
        activity: &'a dyn ActivitySink,
    ) -> Self {
        Self { projects, boards, specs, git, asks, activity }
    }

    /// Runs the use case.
    pub async fn handle(&self, query: DetectMergedCardWorktreesQuery) -> Result<(), PortError> {
        let project_id = ProjectId::new(query.project_id.clone()).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let root = ProjectPath::new(project.path().as_str()).map_err(PortError::rejected)?;
        let board = self.boards.load(&project_id).await?;
        let ask = AskRemoveCardWorktreeHandler::new(
            self.projects,
            self.boards,
            self.specs,
            self.git,
            self.asks,
            self.activity,
        );
        for card in board.cards() {
            let Some(spec) = self.specs.find_by_card(&project_id, card.id()).await? else {
                continue;
            };
            let merged = self
                .git
                .branch_merged_into(&root, spec.branch_name().as_str(), spec.base_branch().as_str())
                .await
                .unwrap_or(false);
            let done = card.stage() == CardStage::Done;
            if !merged && !done {
                continue;
            }
            if self.asks.is_settled(&project_id, card.id()).await? {
                continue;
            }
            let reason = if merged { "merged" } else { "done" };
            let _ = ask
                .handle(AskRemoveCardWorktreeQuery {
                    project_id: query.project_id.clone(),
                    card_id: card.id().as_str().to_owned(),
                    reason: reason.to_owned(),
                })
                .await;
        }
        Ok(())
    }
}
