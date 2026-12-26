#![allow(missing_docs)]
//! [`CardWorktreeSpecDto`].

use orch_domain::CardWorktreeSpec;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardWorktreeSpecDto {
    /// Wire field `card_id`.
    pub card_id: String,
    /// Wire field `base_remote`.
    pub base_remote: String,
    /// Wire field `base_branch`.
    pub base_branch: String,
    /// Wire field `base_sha`.
    pub base_sha: String,
    /// Wire field `branch_name`.
    pub branch_name: String,
    /// Wire field `worktree_path`.
    pub worktree_path: String,
    /// Wire field `materialized`.
    pub materialized: bool,
    /// Wire field `base_from_policy`.
    pub base_from_policy: bool,
    /// Wire field `override_reason`.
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
