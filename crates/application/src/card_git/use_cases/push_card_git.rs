//! [`PushCardGitHandler`].

use domain::{ActivityEventKind, require_force_push_confirm};

use crate::activity::ports::ActivitySink;
use crate::card_git::ports::CardGitRepository;
use crate::card_git::resolve_card_git_folder::CardGitFolders;
use crate::shared::ports::PortError;

/// Push the card branch.
pub struct PushCardGitCommand {
    /// Project.
    pub project_id: String,
    /// Card.
    pub card_id: String,
    /// Force-push.
    pub force: bool,
    /// Destructive confirm for force-push.
    pub confirm_force: bool,
}

/// Pushes the card branch from the worktree only. Never force-pushes without confirm.
pub struct PushCardGitHandler<'a> {
    folders: CardGitFolders<'a>,
    git: &'a dyn CardGitRepository,
    activity: &'a dyn ActivitySink,
}

impl<'a> PushCardGitHandler<'a> {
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
    pub async fn handle(&self, command: PushCardGitCommand) -> Result<(), PortError> {
        require_force_push_confirm(command.force, command.confirm_force)
            .map_err(PortError::rejected)?;
        let folder = self.folders.open(&command.project_id, &command.card_id).await?;
        self.git.push(&folder.worktree, folder.spec.base_remote(), command.force).await?;
        let _ = self.activity.tell(ActivityEventKind::CardGitPushed).await;
        let _ = self.activity.tell(ActivityEventKind::CardGitStatusChanged).await;
        Ok(())
    }
}
