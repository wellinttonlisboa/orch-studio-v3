//! [`AnswerWorktreeRemovalHandler`].

use crate::activity::ports::ActivitySink;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{
    CardWorktreeGit, WorktreeMetadataRepository, WorktreeRemovalAskRepository,
};
use crate::worktree::use_cases::remove_card_worktree::{
    RemoveCardWorktreeHandler, RemoveCardWorktreeQuery,
};
use domain::{ActivityEventKind, CardId, ProjectId, WorktreeRemovalChoice};

/// Keep or remove.
pub struct AnswerWorktreeRemovalCommand {
    /// Project.
    pub project_id: String,
    /// Card.
    pub card_id: String,
    /// `keep` or `remove`.
    pub choice: String,
    /// Required to remove a dirty worktree.
    pub force: bool,
}

/// Applies Keep or Remove. Dirty worktrees refuse Remove unless `force`.
pub struct AnswerWorktreeRemovalHandler<'a> {
    projects: &'a dyn ProjectRepository,
    worktrees: &'a dyn WorktreeMetadataRepository,
    git: &'a dyn CardWorktreeGit,
    asks: &'a dyn WorktreeRemovalAskRepository,
    activity: &'a dyn ActivitySink,
}

impl<'a> AnswerWorktreeRemovalHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        worktrees: &'a dyn WorktreeMetadataRepository,
        git: &'a dyn CardWorktreeGit,
        asks: &'a dyn WorktreeRemovalAskRepository,
        activity: &'a dyn ActivitySink,
    ) -> Self {
        Self { projects, worktrees, git, asks, activity }
    }

    /// Runs the use case.
    pub async fn handle(&self, command: AnswerWorktreeRemovalCommand) -> Result<(), PortError> {
        let choice = WorktreeRemovalChoice::from_str_token(&command.choice)
            .ok_or_else(|| PortError::invalid("request.invalid_value", command.choice.clone()))?;
        let project_id = ProjectId::new(command.project_id.clone()).map_err(PortError::rejected)?;
        let card_id = CardId::new(command.card_id.clone()).map_err(PortError::rejected)?;
        match choice {
            WorktreeRemovalChoice::Keep => {
                self.asks.keep(&project_id, &card_id).await?;
            }
            WorktreeRemovalChoice::Remove => {
                RemoveCardWorktreeHandler::new(self.projects, self.worktrees, self.git)
                    .handle(RemoveCardWorktreeQuery {
                        project_id: command.project_id,
                        card_id: command.card_id,
                        force: command.force,
                    })
                    .await?;
                self.asks.delete(&project_id, &card_id).await?;
            }
        }
        let _ = self.activity.tell(ActivityEventKind::WorktreeChanged).await;
        Ok(())
    }
}

#[cfg(test)]
#[path = "answer_worktree_removal_test.rs"]
mod handler_test;
