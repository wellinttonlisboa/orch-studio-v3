use orch_domain::CardWorktree;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardWorktreeDto {
    pub card_id: String,
    pub branch: String,
    pub path: String,
    pub head_commit: String,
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
