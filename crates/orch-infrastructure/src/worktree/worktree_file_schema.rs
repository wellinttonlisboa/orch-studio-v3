//! Worktree JSON schema (infrastructure only).

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct StoredWorktree {
    pub(super) card_id: String,
    pub(super) branch: String,
    pub(super) path: String,
    pub(super) head_commit: String,
    pub(super) dirty: bool,
}
