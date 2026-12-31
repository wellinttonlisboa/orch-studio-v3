//! [`GetCardGitDiffHandler`].

use domain::{CardGitDiff, CardGitPath};

use crate::card_git::ports::CardGitRepository;
use crate::card_git::resolve_card_git_folder::CardGitFolders;
use crate::shared::ports::PortError;

/// Diff of one file, or of every changed file when `path` is empty.
pub struct GetCardGitDiffQuery {
    /// Project.
    pub project_id: String,
    /// Card.
    pub card_id: String,
    /// File. Empty means every changed file.
    pub path: Option<String>,
}

/// Diff payload.
pub struct GetCardGitDiffOutput {
    /// Diffs.
    pub diffs: Vec<CardGitDiff>,
}

/// Reads diffs from the card worktree only.
pub struct GetCardGitDiffHandler<'a> {
    folders: CardGitFolders<'a>,
    git: &'a dyn CardGitRepository,
}

impl<'a> GetCardGitDiffHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(folders: CardGitFolders<'a>, git: &'a dyn CardGitRepository) -> Self {
        Self { folders, git }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: GetCardGitDiffQuery,
    ) -> Result<GetCardGitDiffOutput, PortError> {
        let folder = self.folders.open(&query.project_id, &query.card_id).await?;
        if let Some(path) = query.path.filter(|own| !own.is_empty()) {
            let parsed = CardGitPath::new(path).map_err(PortError::rejected)?;
            self.folders.guard_paths(&folder, std::slice::from_ref(&parsed)).await?;
            let diff = self.git.diff(&folder.worktree, parsed.as_str()).await?;
            return Ok(GetCardGitDiffOutput { diffs: vec![diff] });
        }
        let diffs = self.git.diffs(&folder.worktree).await?;
        Ok(GetCardGitDiffOutput { diffs })
    }
}
