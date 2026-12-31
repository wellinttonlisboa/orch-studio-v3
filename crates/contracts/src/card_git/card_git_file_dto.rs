//! Card git file row transport contract.

use domain::CardGitFile;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Changed file of a card worktree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardGitFileDto {
    /// Worktree-relative path.
    pub path: String,
    /// `staged`, `unstaged`, or `untracked`.
    pub area: String,
    /// Lines added.
    pub additions: u32,
    /// Lines removed.
    pub deletions: u32,
}

impl From<&CardGitFile> for CardGitFileDto {
    fn from(value: &CardGitFile) -> Self {
        Self {
            path: value.path().to_owned(),
            area: value.area().as_str().to_owned(),
            additions: value.additions(),
            deletions: value.deletions(),
        }
    }
}
