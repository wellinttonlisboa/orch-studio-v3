//! Card git commit transport contract.

use domain::CardGitCommit;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Commit already on the card branch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardGitCommitDto {
    /// Full sha.
    pub sha: String,
    /// First line of the message.
    pub subject: String,
    /// Author name.
    pub author: String,
}

impl From<&CardGitCommit> for CardGitCommitDto {
    fn from(value: &CardGitCommit) -> Self {
        Self {
            sha: value.sha().to_owned(),
            subject: value.subject().to_owned(),
            author: value.author().to_owned(),
        }
    }
}
