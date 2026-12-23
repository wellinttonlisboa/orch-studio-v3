//! [`RagIndexStatus`] snapshot.

/// Observed state of the on-disk RAG index for a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RagIndexStatus {
    enabled: bool,
    indexed: bool,
    document_count: u32,
    chunk_count: u32,
    last_indexed_at_unix_ms: Option<i64>,
    last_error: Option<String>,
}

impl RagIndexStatus {
    /// Creates a status snapshot.
    #[must_use]
    pub const fn new(
        enabled: bool,
        indexed: bool,
        document_count: u32,
        chunk_count: u32,
        last_indexed_at_unix_ms: Option<i64>,
        last_error: Option<String>,
    ) -> Self {
        Self {
            enabled,
            indexed,
            document_count,
            chunk_count,
            last_indexed_at_unix_ms,
            last_error,
        }
    }

    /// Whether RAG is enabled in configuration.
    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.enabled
    }

    /// Whether at least one successful index build exists.
    #[must_use]
    pub const fn indexed(&self) -> bool {
        self.indexed
    }

    /// Number of source documents in the index.
    #[must_use]
    pub const fn document_count(&self) -> u32 {
        self.document_count
    }

    /// Total chunks stored.
    #[must_use]
    pub const fn chunk_count(&self) -> u32 {
        self.chunk_count
    }

    /// Unix milliseconds of the last successful reindex, when known.
    #[must_use]
    pub const fn last_indexed_at_unix_ms(&self) -> Option<i64> {
        self.last_indexed_at_unix_ms
    }

    /// Last indexing error message, when the most recent run failed.
    #[must_use]
    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }
}