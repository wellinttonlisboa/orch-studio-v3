//! RAG bounded-context errors.

use thiserror::Error;

/// Validation and invariant failures for retrieval-augmented generation settings.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RagError {
    /// Glob pattern could not be parsed.
    #[error("invalid glob pattern: {0}")]
    InvalidGlob(String),
    /// Chunk sizing is inconsistent.
    #[error("invalid chunk_size: must be greater than chunk_overlap")]
    InvalidChunkSizing,
    /// Search query rejected.
    #[error("invalid search query: {0}")]
    InvalidQuery(String),
}
