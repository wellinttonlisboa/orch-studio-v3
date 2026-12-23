//! Git status transport contract.

use orch_domain::GitStatus;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::git_changed_file_dto::GitChangedFileDto;

/// Git status snapshot DTO.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct GitStatusDto {
    /// Current branch when in a repository.
    pub branch: Option<String>,
    /// True when there are no pending changes.
    pub is_clean: bool,
    /// Commits ahead of upstream.
    pub ahead: u32,
    /// Commits behind upstream.
    pub behind: u32,
    /// Changed files.
    pub files: Vec<GitChangedFileDto>,
}

impl From<GitStatus> for GitStatusDto {
    fn from(value: GitStatus) -> Self {
        Self {
            branch: value.branch().map(str::to_owned),
            is_clean: value.is_clean(),
            ahead: value.ahead(),
            behind: value.behind(),
            files: value.files().iter().map(GitChangedFileDto::from).collect(),
        }
    }
}
