#![allow(missing_docs)]
use orch_domain::WorktreeDriftStatus;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct WorktreeDriftStatusDto {
    /// Wire field `behind_count`.
    pub behind_count: u32,
    /// Wire field `ahead_count`.
    pub ahead_count: u32,
    /// Wire field `base_branch`.
    pub base_branch: String,
    /// Wire field `base_sha`.
    pub base_sha: String,
    /// Wire field `latest_base_sha`.
    pub latest_base_sha: String,
    /// Wire field `dirty_files`.
    pub dirty_files: Vec<String>,
    /// Wire field `has_conflicts`.
    pub has_conflicts: bool,
    /// Wire field `offline_fallback`.
    pub offline_fallback: bool,
}

impl From<WorktreeDriftStatus> for WorktreeDriftStatusDto {
    fn from(value: WorktreeDriftStatus) -> Self {
        Self {
            behind_count: value.behind_count(),
            ahead_count: value.ahead_count(),
            base_branch: value.base_branch().to_owned(),
            base_sha: value.base_sha().to_owned(),
            latest_base_sha: value.latest_base_sha().to_owned(),
            dirty_files: value.dirty_files().to_vec(),
            has_conflicts: value.has_conflicts(),
            offline_fallback: value.offline_fallback(),
        }
    }
}
