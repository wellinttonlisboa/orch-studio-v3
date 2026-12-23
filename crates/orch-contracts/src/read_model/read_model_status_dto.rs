//! [`ReadModelStatusDto`].

use orch_domain::ReadModelStatus;
use serde::{Deserialize, Serialize};
use specta::Type;

/// SQLite workspace index statistics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct ReadModelStatusDto {
    pub schema_version: u32,
    pub last_rebuilt_unix_ms: Option<i64>,
    pub project_count: u64,
    pub card_count: u64,
    pub sprint_count: u64,
    pub knowledge_count: u64,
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
