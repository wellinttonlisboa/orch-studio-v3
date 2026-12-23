//! Update RAG config input.

use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Request body for updating RAG settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct UpdateRagConfigInputDto {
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
