//! Persistence snapshot for [`super::ProjectMemory`].

use super::memory_id::MemoryId;

/// Field bundle for rehydrating a project memory from storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectMemoryRecord {
    pub id: MemoryId,
    pub title: String,
    pub content: String,
    pub tags: Vec<String>,
    pub source: String,
    pub kind: String,
    pub created_at_unix_ms: i64,
    pub updated_at_unix_ms: i64,
}
