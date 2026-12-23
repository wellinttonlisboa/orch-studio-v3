//! [`ReadModelStatusDto`].

use orch_domain::ReadModelStatus;
use serde::{Deserialize, Serialize};
use specta::Type;

/// SQLite workspace index statistics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ReadModelStatusDto {
    /// Schema version of the index file.
    pub schema_version: u32,
    /// Last full rebuild instant (Unix ms).
    pub last_rebuilt_unix_ms: Option<i64>,
    /// Indexed project count.
    pub project_count: u64,
    /// Indexed card count.
    pub card_count: u64,
    /// Indexed sprint count.
    pub sprint_count: u64,
    /// Indexed knowledge row count.
    pub knowledge_count: u64,
    /// Indexed skill count.
    pub skill_count: u64,
}

impl From<ReadModelStatus> for ReadModelStatusDto {
    fn from(value: ReadModelStatus) -> Self {
        Self {
            schema_version: value.schema_version(),
            last_rebuilt_unix_ms: value.last_rebuilt_unix_ms(),
            project_count: value.project_count(),
            card_count: value.card_count(),
            sprint_count: value.sprint_count(),
            knowledge_count: value.knowledge_count(),
            skill_count: value.skill_count(),
        }
    }
}
