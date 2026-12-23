//! Git changed file row transport contract.

use orch_domain::GitChangedFile;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Changed file row on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct GitChangedFileDto {
    /// Repository-relative path.
    pub path: String,
    /// Normalized change kind token.
    pub kind: String,
}

impl From<&GitChangedFile> for GitChangedFileDto {
    fn from(value: &GitChangedFile) -> Self {
        Self { path: value.path().to_owned(), kind: value.kind().as_str().to_owned() }
    }
}
