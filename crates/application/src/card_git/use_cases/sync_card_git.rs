//! [`SyncCardGitHandler`].

use domain::ActivityEventKind;

use crate::activity::ports::ActivitySink;
use crate::card_git::ports::CardGitRepository;
use crate::card_git::resolve_card_git_folder::CardGitFolders;
use crate::shared::ports::PortError;

/// Sync the card branch with its base.
pub struct SyncCardGitCommand {
    /// Project.
    pub project_id: String,
    /// Card.
    pub card_id: String,
}

/// Fetches and rebases the card branch onto the base, inside the worktree only.
pub struct SyncCardGitHandler<'a> {
    folders: CardGitFolders<'a>,
    git: &'a dyn CardGitRepository,
    activity: &'a dyn ActivitySink,
}

impl<'a> SyncCardGitHandler<'a> {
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
    pub async fn handle(&self, command: SyncCardGitCommand) -> Result<(), PortError> {
        let folder = self.folders.open(&command.project_id, &command.card_id).await?;
        self.git
            .sync(&folder.worktree, folder.spec.base_remote(), folder.spec.base_branch().as_str())
            .await?;
        let _ = self.activity.tell(ActivityEventKind::CardGitStatusChanged).await;
        Ok(())
    }
}
