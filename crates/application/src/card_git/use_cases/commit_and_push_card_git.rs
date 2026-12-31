//! [`CommitAndPushCardGitHandler`].

use crate::card_git::use_cases::commit_card_git::{CommitCardGitCommand, CommitCardGitHandler};
use crate::card_git::use_cases::push_card_git::{PushCardGitCommand, PushCardGitHandler};
use crate::shared::ports::PortError;

/// Commit staged files and push the card branch.
pub struct CommitAndPushCardGitCommand {
    /// Project.
    pub project_id: String,
    /// Card.
    pub card_id: String,
    /// Message.
    pub message: String,
}

/// Result of commit and push.
pub struct CommitAndPushCardGitOutput {
    /// New commit sha.
    pub sha: String,
}

/// Commits in the card worktree, then pushes without force.
pub struct CommitAndPushCardGitHandler<'a> {
    commit: CommitCardGitHandler<'a>,
    push: PushCardGitHandler<'a>,
}

impl<'a> CommitAndPushCardGitHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(commit: CommitCardGitHandler<'a>, push: PushCardGitHandler<'a>) -> Self {
        Self { commit, push }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        command: CommitAndPushCardGitCommand,
    ) -> Result<CommitAndPushCardGitOutput, PortError> {
        let committed = self
            .commit
            .handle(CommitCardGitCommand {
                project_id: command.project_id.clone(),
                card_id: command.card_id.clone(),
                message: command.message,
            })
            .await?;
        self.push
            .handle(PushCardGitCommand {
                project_id: command.project_id,
                card_id: command.card_id,
                force: false,
                confirm_force: false,
            })
            .await?;
        Ok(CommitAndPushCardGitOutput { sha: committed.sha })
    }
}
