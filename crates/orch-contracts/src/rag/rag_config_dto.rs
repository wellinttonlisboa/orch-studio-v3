//! RAG configuration DTO.

use orch_domain::RagConfig;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// RAG settings on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct RagConfigDto {
    /// Whether RAG is enabled.
    pub enabled: bool,
    /// Chunk size in characters.
    pub chunk_size: u32,
    /// Chunk overlap in characters.
    pub chunk_overlap: u32,
    /// Include globs.
    pub include_globs: Vec<String>,
    /// Exclude globs.
    pub exclude_globs: Vec<String>,
}

impl From<RagConfig> for RagConfigDto {
    fn from(value: RagConfig) -> Self {
        Self {
            enabled: value.enabled(),
            chunk_size: value.chunk_size(),
            chunk_overlap: value.chunk_overlap(),
            include_globs: value.include_globs().to_vec(),
            exclude_globs: value.exclude_globs().to_vec(),
        }
    }
}
