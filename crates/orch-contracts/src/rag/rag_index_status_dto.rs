//! RAG index status DTO.

use orch_domain::RagIndexStatus;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Observed RAG index metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct RagIndexStatusDto {
    /// Config enabled flag mirrored for convenience.
    pub enabled: bool,
    /// Whether a non-empty index exists.
    pub indexed: bool,
    /// Indexed document count.
    pub document_count: u32,
    /// Indexed chunk count.
    pub chunk_count: u32,
    /// Last successful index time (Unix ms).
    #[specta(type = Option<f64>)]
    pub last_indexed_at_unix_ms: Option<i64>,
    /// Last error message.
    pub last_error: Option<String>,
}

impl From<RagIndexStatus> for RagIndexStatusDto {
    fn from(value: RagIndexStatus) -> Self {
        Self {
            enabled: value.enabled(),
            indexed: value.indexed(),
            document_count: value.document_count(),
            chunk_count: value.chunk_count(),
            last_indexed_at_unix_ms: value.last_indexed_at_unix_ms(),
            last_error: value.last_error().map(str::to_owned),
        }
    }
}
