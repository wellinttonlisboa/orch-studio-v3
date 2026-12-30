//! Child card on the wire.

use domain::ChildCard;
use serde::{Deserialize, Serialize};
use specta::Type;

/// One child card of an initiative.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ChildCardDto {
    /// Project.
    pub project_id: String,
    /// Board card, once created.
    pub card_id: Option<String>,
    /// Title.
    pub title: String,
    /// Wave.
    pub wave: u32,
    /// Whether this card publishes the contract.
    pub producer: bool,
    /// Projects mounted read-only.
    pub depends_on: Vec<String>,
    /// Status token.
    pub status: String,
    /// Worktree path.
    pub worktree_path: Option<String>,
    /// Branch.
    pub branch: Option<String>,
    /// Live run.
    pub run_id: Option<String>,
}

impl From<&ChildCard> for ChildCardDto {
    fn from(value: &ChildCard) -> Self {
        Self {
            project_id: value.project_id().to_owned(),
            card_id: value.card_id().map(str::to_owned),
            title: value.title().to_owned(),
            wave: value.wave(),
            producer: value.producer(),
            depends_on: value.depends_on().to_vec(),
            status: value.status().as_str().to_owned(),
            worktree_path: value.worktree_path().map(str::to_owned),
            branch: value.branch().map(str::to_owned),
            run_id: value.run_id().map(str::to_owned),
        }
    }
}
