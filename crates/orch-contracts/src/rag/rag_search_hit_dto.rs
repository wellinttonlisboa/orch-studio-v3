//! RAG search hit DTO.

use orch_domain::RagSearchHit;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Ranked search result row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type, ToSchema)]
pub struct RagSearchHitDto {
    /// Source path relative to the project root.
    pub source_path: String,
    /// Source kind token.
    pub source_kind: String,
    /// Snippet text.
    pub snippet: String,
    /// Relevance score.
    pub score: f64,
    /// Chunk index within the source.
    pub chunk_index: u32,
}

impl From<RagSearchHit> for RagSearchHitDto {
    fn from(value: RagSearchHit) -> Self {
        Self {
            source_path: value.source_path().to_owned(),
            source_kind: value.source_kind().as_str().to_owned(),
            snippet: value.snippet().to_owned(),
            score: value.score(),
            chunk_index: value.chunk_index(),
        }
    }
}
