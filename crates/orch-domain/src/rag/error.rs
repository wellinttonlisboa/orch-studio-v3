//! RAG bounded-context errors.

use thiserror::Error;

/// Validation and invariant failures for retrieval-augmented generation settings.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RagError {
    /// Glob pattern could not be parsed.
    #[error("rag.invalid_pattern: {0}")]
    InvalidGlob(String),
    /// Chunk sizing is inconsistent.
    #[error("rag.invalid_chunk_size")]
    InvalidChunkSizing,
    /// Search query rejected.
    #[error("rag.invalid_query")]
    InvalidQuery(String),
}
