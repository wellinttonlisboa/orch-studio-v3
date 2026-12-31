//! [`AskRemoveCardWorktreeHandler`] — never deletes; only records the ask.

use std::path::Path;

use crate::activity::ports::ActivitySink;
use crate::board::ports::BoardRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{
    CardWorktreeGit, CardWorktreeSpecRepository, WorktreeRemovalAskRepository,
};
use domain::{ActivityEventKind, CardId, ProjectId, WorktreeRemovalAsk, WorktreeRemovalReason};

/// Why the ask is made.
pub struct AskRemoveCardWorktreeQuery {
    /// Project.
    pub project_id: String,
    /// Card.
    pub card_id: String,
    /// `merged` or `done`.
    pub reason: String,
}

/// Records that a person must choose Keep or Remove.
pub struct AskRemoveCardWorktreeHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    specs: &'a dyn CardWorktreeSpecRepository,
    git: &'a dyn CardWorktreeGit,
    asks: &'a dyn WorktreeRemovalAskRepository,
    activity: &'a dyn ActivitySink,
}

impl<'a> AskRemoveCardWorktreeHandler<'a> {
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

    /// Runs the use case. Missing worktrees are ignored.
    pub async fn handle(&self, query: AskRemoveCardWorktreeQuery) -> Result<(), PortError> {
        let reason = WorktreeRemovalReason::from_str_token(&query.reason)
            .ok_or_else(|| PortError::invalid("request.invalid_value", query.reason.clone()))?;
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let board = self.boards.load(&project_id).await?;
        let card = board.card(&card_id).ok_or_else(|| PortError::missing("card.not_found", ""))?;
        if self.asks.is_settled(&project_id, &card_id).await? {
            return Ok(());
        }
        let Some(spec) = self.specs.find_by_card(&project_id, &card_id).await? else {
            return Ok(());
        };
        let folder = Path::new(project.path().as_str()).join(spec.worktree_path());
        let absolute = folder.to_string_lossy().into_owned();
        if !self.git.is_worktree(&absolute).await {
            return Ok(());
        }
        let dirty = self.git.is_dirty(&absolute).await?;
        let ask = WorktreeRemovalAsk::new(
            project_id.as_str(),
            card_id.as_str(),
            card.display_id(),
            spec.branch_name().as_str(),
            spec.worktree_path(),
            dirty,
            reason,
        );
        self.asks.save(&ask).await?;
        let _ = self.activity.tell(ActivityEventKind::NeedsYou).await;
        let _ = self.activity.tell(ActivityEventKind::WorktreeChanged).await;
        Ok(())
    }
}
