//! JSON schema for stored card worktree specs.

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct StoredCardWorktreeSpec {
    pub(super) card_id: String,
    pub(super) base_remote: String,
    pub(super) base_branch: String,
    pub(super) base_sha: String,
    pub(super) branch_name: String,
    pub(super) worktree_path: String,
    pub(super) materialized: bool,
    pub(super) base_from_policy: bool,
    pub(super) override_reason: Option<String>,
}
