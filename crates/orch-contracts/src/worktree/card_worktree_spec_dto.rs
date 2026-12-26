//! [`CardWorktreeSpecDto`].

use orch_domain::CardWorktreeSpec;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
/// Layer-2 card worktree spec on the wire.
pub struct CardWorktreeSpecDto {
    /// card_id field on the wire.
    pub card_id: String,
    /// base_remote field on the wire.
    pub base_remote: String,
    /// base_branch field on the wire.
    pub base_branch: String,
    /// base_sha field on the wire.
    pub base_sha: String,
    /// branch_name field on the wire.
    pub branch_name: String,
    /// worktree_path field on the wire.
    pub worktree_path: String,
    /// materialized field on the wire.
    pub materialized: bool,
    /// base_from_policy field on the wire.
    pub base_from_policy: bool,
    /// override_reason field on the wire.
    pub override_reason: Option<String>,
}

impl From<CardWorktreeSpec> for CardWorktreeSpecDto {
    fn from(value: CardWorktreeSpec) -> Self {
        Self {
            card_id: value.card_id().as_str().to_owned(),
            base_remote: value.base_remote().to_owned(),
            base_branch: value.base_branch().as_str().to_owned(),
            base_sha: value.base_sha().to_owned(),
            branch_name: value.branch_name().as_str().to_owned(),
            worktree_path: value.worktree_path().to_owned(),
            materialized: value.materialized(),
            base_from_policy: value.base_from_policy(),
            override_reason: value.override_reason().map(str::to_owned),
        }
    }
}
