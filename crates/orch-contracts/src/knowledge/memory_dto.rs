use orch_domain::ProjectMemory;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct MemoryDto {
    pub id: String,
    pub title: String,
    pub content: String,
    pub tags: Vec<String>,
    pub source: String,
    pub kind: String,
    pub created_at_unix_ms: i64,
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
