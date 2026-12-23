//! Project memory transport contract.

use orch_domain::ProjectMemory;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Durable project memory on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct MemoryDto {
    /// Stable memory id.
    pub id: String,
    /// Title.
    pub title: String,
    /// Body content.
    pub content: String,
    /// Tags for filtering.
    pub tags: Vec<String>,
    /// Provenance label.
    pub source: String,
    /// Kind label.
    pub kind: String,
    /// Created at (Unix ms).
    #[specta(type = f64)]
    pub created_at_unix_ms: i64,
    /// Last updated at (Unix ms).
    #[specta(type = f64)]
    pub updated_at_unix_ms: i64,
}

impl From<ProjectMemory> for MemoryDto {
    fn from(value: ProjectMemory) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            title: value.title().to_owned(),
            content: value.content().to_owned(),
            tags: value.tags().to_vec(),
            source: value.source().to_owned(),
            kind: value.kind().to_owned(),
            created_at_unix_ms: value.created_at_unix_ms(),
            updated_at_unix_ms: value.updated_at_unix_ms(),
        }
    }
}
