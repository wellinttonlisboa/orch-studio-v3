//! [`FetchCardGitHandler`].

use domain::ActivityEventKind;

use crate::activity::ports::ActivitySink;
use crate::card_git::ports::CardGitRepository;
use crate::card_git::resolve_card_git_folder::CardGitFolders;
use crate::shared::ports::PortError;

/// Fetch remotes of a card worktree.
pub struct FetchCardGitCommand {
    /// Project.
    pub project_id: String,
    /// Card.
    pub card_id: String,
}

/// Fetches from the card worktree only.
pub struct FetchCardGitHandler<'a> {
    folders: CardGitFolders<'a>,
    git: &'a dyn CardGitRepository,
    activity: &'a dyn ActivitySink,
}

impl<'a> FetchCardGitHandler<'a> {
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
    pub async fn handle(&self, command: FetchCardGitCommand) -> Result<(), PortError> {
        let folder = self.folders.open(&command.project_id, &command.card_id).await?;
        self.git.fetch(&folder.worktree, folder.spec.base_remote()).await?;
        let _ = self.activity.tell(ActivityEventKind::CardGitStatusChanged).await;
        Ok(())
    }
}
