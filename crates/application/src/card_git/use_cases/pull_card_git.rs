//! [`PullCardGitHandler`].

use domain::ActivityEventKind;

use crate::activity::ports::ActivitySink;
use crate::card_git::ports::CardGitRepository;
use crate::card_git::resolve_card_git_folder::CardGitFolders;
use crate::shared::ports::PortError;

/// Pull the card branch with rebase.
pub struct PullCardGitCommand {
    /// Project.
    pub project_id: String,
    /// Card.
    pub card_id: String,
}

/// Pulls with rebase inside the card worktree only.
pub struct PullCardGitHandler<'a> {
    folders: CardGitFolders<'a>,
    git: &'a dyn CardGitRepository,
    activity: &'a dyn ActivitySink,
}

impl<'a> PullCardGitHandler<'a> {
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
    pub async fn handle(&self, command: PullCardGitCommand) -> Result<(), PortError> {
        let folder = self.folders.open(&command.project_id, &command.card_id).await?;
        self.git
            .pull_rebase(
                &folder.worktree,
                folder.spec.base_remote(),
                folder.spec.base_branch().as_str(),
            )
            .await?;
        let _ = self.activity.tell(ActivityEventKind::CardGitStatusChanged).await;
        Ok(())
    }
}
