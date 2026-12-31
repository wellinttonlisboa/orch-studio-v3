//! [`GenerateCardGitMessageHandler`].

use domain::CardGitArea;

use crate::card_git::ports::CardGitRepository;
use crate::card_git::resolve_card_git_folder::CardGitFolders;
use crate::shared::ports::PortError;

/// Suggest a commit message from staged files.
pub struct GenerateCardGitMessageQuery {
    /// Project.
    pub project_id: String,
    /// Card.
    pub card_id: String,
}

/// Suggested message.
pub struct GenerateCardGitMessageOutput {
    /// Message text.
    pub message: String,
}

/// Builds a commit message from the staged files of the card worktree.
pub struct GenerateCardGitMessageHandler<'a> {
    folders: CardGitFolders<'a>,
    git: &'a dyn CardGitRepository,
}

impl<'a> GenerateCardGitMessageHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(folders: CardGitFolders<'a>, git: &'a dyn CardGitRepository) -> Self {
        Self { folders, git }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: GenerateCardGitMessageQuery,
    ) -> Result<GenerateCardGitMessageOutput, PortError> {
        let folder = self.folders.open(&query.project_id, &query.card_id).await?;
        let snapshot =
            self.git.snapshot(&folder.worktree, folder.spec.base_branch().as_str()).await?;
        let staged: Vec<_> =
            snapshot.files.iter().filter(|file| file.area() == CardGitArea::Staged).collect();
        let message = if staged.is_empty() {
            folder.human_id.clone()
        } else if staged.len() == 1 {
            format!("Update {}", staged[0].path())
        } else {
            format!("Update {} files", staged.len())
        };
        Ok(GenerateCardGitMessageOutput { message })
    }
}
