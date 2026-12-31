//! Card git diff transport contract.

use domain::CardGitDiff;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Diff of one file in a card worktree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardGitDiffDto {
    /// Worktree-relative path.
    pub path: String,
    /// Unified patch.
    pub patch: String,
    /// Contents before.
    pub old_contents: String,
    /// Contents after.
    pub new_contents: String,
}

impl From<&CardGitDiff> for CardGitDiffDto {
    fn from(value: &CardGitDiff) -> Self {
        Self {
            path: value.path().to_owned(),
            patch: value.patch().to_owned(),
            old_contents: value.old_contents().to_owned(),
            new_contents: value.new_contents().to_owned(),
        }
    }
}

/// Diffs of a card worktree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardGitDiffsDto {
    /// One entry per file.
    pub diffs: Vec<CardGitDiffDto>,
}
