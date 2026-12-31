//! [`UnstageCardGitFilesHandler`].

use domain::ActivityEventKind;

use crate::activity::ports::ActivitySink;
use crate::card_git::parse_card_git_paths::{card_git_path_strings, parse_card_git_paths};
use crate::card_git::ports::CardGitRepository;
use crate::card_git::resolve_card_git_folder::CardGitFolders;
use crate::shared::ports::PortError;

/// Unstage files in a card worktree.
pub struct UnstageCardGitFilesCommand {
    /// Project.
    pub project_id: String,
    /// Card.
    pub card_id: String,
    /// Paths. Empty unstages every staged path.
    pub paths: Vec<String>,
}

/// Unstages files in the card worktree only.
pub struct UnstageCardGitFilesHandler<'a> {
    folders: CardGitFolders<'a>,
    git: &'a dyn CardGitRepository,
    activity: &'a dyn ActivitySink,
}

impl<'a> UnstageCardGitFilesHandler<'a> {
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
    pub async fn handle(&self, command: UnstageCardGitFilesCommand) -> Result<(), PortError> {
        let folder = self.folders.open(&command.project_id, &command.card_id).await?;
        let paths = parse_card_git_paths(command.paths)?;
        self.folders.guard_paths(&folder, &paths).await?;
        self.git.unstage(&folder.worktree, &card_git_path_strings(&paths)).await?;
        let _ = self.activity.tell(ActivityEventKind::CardGitStatusChanged).await;
        Ok(())
    }
}
