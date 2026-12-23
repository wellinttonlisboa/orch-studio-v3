//! [`RagChunk`] indexed segment.

/// A single searchable text segment derived from a source document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RagChunk {
    source_path: String,
    source_kind: super::rag_search_hit::RagSourceKind,
    chunk_index: u32,
    text: String,
}

impl RagChunk {
    /// Constructs a chunk.
    #[must_use]
    pub fn new(
        source_path: impl Into<String>,
        source_kind: super::rag_search_hit::RagSourceKind,
        chunk_index: u32,
        text: impl Into<String>,
    ) -> Self {
        Self {
            source_path: source_path.into(),
            source_kind,
            chunk_index,
            text: text.into(),
        }
    }

    /// Relative path of the originating file.
    #[must_use]
    pub fn source_path(&self) -> &str {
        &self.source_path
    }

    /// Classification of the source tree.
    #[must_use]
    pub const fn source_kind(&self) -> super::rag_search_hit::RagSourceKind {
        self.source_kind
    }

    /// Zero-based chunk ordinal within the source file.
    #[must_use]
    pub const fn chunk_index(&self) -> u32 {
        self.chunk_index
    }

    /// Full chunk body used for indexing.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}