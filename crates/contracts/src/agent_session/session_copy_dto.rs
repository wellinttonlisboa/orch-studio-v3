//! Copy of the project where a conversation works.

use application::agent_session::use_cases::GetSessionCopyChangesOutput;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::agent_run::FileChangeDto;

/// What a conversation did in its copy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SessionCopyChangesDto {
    /// Each file that is not as it was in the beginning.
    pub files: Vec<FileChangeDto>,
    /// Commits that the agent made.
    pub commits: u32,
    /// Whether a person began to decide its conflicts.
    pub is_merging: bool,
}

impl From<GetSessionCopyChangesOutput> for SessionCopyChangesDto {
    fn from(value: GetSessionCopyChangesOutput) -> Self {
        let GetSessionCopyChangesOutput { changes, is_merging } = value;
        let files = changes.files.into_iter().map(Into::into).collect();
        Self { files, commits: changes.commits, is_merging }
    }
}

/// How to end a copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CloseSessionCopyBody {
    /// Whether the changes go to the project; they are lost otherwise.
    pub bring: bool,
}
