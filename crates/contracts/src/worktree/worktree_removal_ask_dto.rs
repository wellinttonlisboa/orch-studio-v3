//! [`WorktreeRemovalAskDto`].

use domain::WorktreeRemovalAsk;
use serde::{Deserialize, Serialize};
use specta::Type;

/// One pending Keep or Remove ask on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct WorktreeRemovalAskDto {
    /// Project.
    pub project_id: String,
    /// Card.
    pub card_id: String,
    /// Short display id.
    pub human_id: String,
    /// Branch of the worktree.
    pub branch: String,
    /// Relative folder.
    pub path: String,
    /// Uncommitted files are present.
    pub dirty: bool,
    /// `merged` or `done`.
    pub reason: String,
}

impl From<WorktreeRemovalAsk> for WorktreeRemovalAskDto {
    fn from(value: WorktreeRemovalAsk) -> Self {
        Self {
            project_id: value.project_id().to_owned(),
            card_id: value.card_id().to_owned(),
            human_id: value.human_id().to_owned(),
            branch: value.branch().to_owned(),
            path: value.path().to_owned(),
            dirty: value.dirty(),
            reason: value.reason().as_str().to_owned(),
        }
    }
}
