//! Transport DTO.

use orch_domain::CardWorktree;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
/// JSON-serializable DTO.
pub struct CardWorktreeDto {
    /// `card_id` field.
    pub card_id: String,
    /// `branch` field.
    pub branch: String,
    /// `path` field.
    pub path: String,
    /// `head_commit` field.
    pub head_commit: String,
    /// `dirty` field.
    pub dirty: bool,
}

impl From<CardWorktree> for CardWorktreeDto {
    fn from(value: CardWorktree) -> Self {
        Self {
            card_id: value.card_id().as_str().to_owned(),
            branch: value.branch().to_owned(),
            path: value.path().to_owned(),
            head_commit: value.head_commit().to_owned(),
            dirty: value.dirty(),
        }
    }
}
