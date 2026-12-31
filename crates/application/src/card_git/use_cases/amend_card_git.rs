//! [`AmendCardGitHandler`].

use domain::{ActivityEventKind, CommitMessage};

use crate::activity::ports::ActivitySink;
use crate::card_git::ports::CardGitRepository;
use crate::card_git::resolve_card_git_folder::CardGitFolders;
use crate::shared::ports::PortError;

/// Amend the last commit of a card worktree.
pub struct AmendCardGitCommand {
    /// Project.
    pub project_id: String,
    /// Card.
    pub card_id: String,
    /// Message.
    pub message: String,
}

/// Result of an amend.
pub struct AmendCardGitOutput {
    /// New commit sha.
    pub sha: String,
}

/// Amends the last commit in the card worktree only.
pub struct AmendCardGitHandler<'a> {
    folders: CardGitFolders<'a>,
    git: &'a dyn CardGitRepository,
    activity: &'a dyn ActivitySink,
}

impl<'a> AmendCardGitHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        folders: CardGitFolders<'a>,
        git: &'a dyn CardGitRepository,
        activity: &'a dyn ActivitySink,
    ) -> Self {
        Self { folders, git, activity }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        command: AmendCardGitCommand,
    ) -> Result<AmendCardGitOutput, PortError> {
        let message = CommitMessage::new(command.message).map_err(PortError::rejected)?;
        let folder = self.folders.open(&command.project_id, &command.card_id).await?;
        let sha = self.git.amend(&folder.worktree, &message).await?;
        let _ = self.activity.tell(ActivityEventKind::CardGitCommitCreated).await;
        let _ = self.activity.tell(ActivityEventKind::CardGitStatusChanged).await;
        Ok(AmendCardGitOutput { sha })
    }
}
