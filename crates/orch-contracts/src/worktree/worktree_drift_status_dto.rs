use orch_domain::WorktreeDriftStatus;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
/// Drift between a card branch and its integration base.
pub struct WorktreeDriftStatusDto {
    /// behind_count field on the wire.
    pub behind_count: u32,
    /// ahead_count field on the wire.
    pub ahead_count: u32,
    /// base_branch field on the wire.
    pub base_branch: String,
    /// base_sha field on the wire.
    pub base_sha: String,
    /// latest_base_sha field on the wire.
    pub latest_base_sha: String,
    /// dirty_files field on the wire.
    pub dirty_files: Vec<String>,
    /// has_conflicts field on the wire.
    pub has_conflicts: bool,
    /// offline_fallback field on the wire.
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
