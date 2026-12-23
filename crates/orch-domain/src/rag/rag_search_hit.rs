//! [`RagSearchHit`] query result row.

/// Origin of an indexed chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RagSourceKind {
    /// File under `.orch-v3/knowledge/`.
    Knowledge,
    /// Project workspace file matched by include globs.
    ProjectFile,
}

impl RagSourceKind {
    /// Wire/token representation.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Knowledge => "knowledge",
            Self::ProjectFile => "project_file",
        }
    }

    /// Parses a token from persistence or APIs.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "knowledge" => Some(Self::Knowledge),
            "project_file" => Some(Self::ProjectFile),
            _ => None,
        }
    }
}

/// A ranked search hit returned to callers.
#[derive(Debug, Clone, PartialEq)]
pub struct RagSearchHit {
    source_path: String,
    source_kind: RagSourceKind,
    snippet: String,
    score: f64,
    chunk_index: u32,
}

impl RagSearchHit {
    /// Constructs a hit.
    #[must_use]
    pub fn new(
        source_path: impl Into<String>,
        source_kind: RagSourceKind,
        snippet: impl Into<String>,
        score: f64,
        chunk_index: u32,
    ) -> Self {
        Self {
            source_path: source_path.into(),
            source_kind,
            snippet: snippet.into(),
            score,
            chunk_index,
        }
    }

    /// Relative path of the match.
    #[must_use]
    pub fn source_path(&self) -> &str {
        &self.source_path
    }

    /// Source classification.
    #[must_use]
    pub const fn source_kind(&self) -> RagSourceKind {
        self.source_kind
    }

    /// Highlight-oriented excerpt.
    #[must_use]
    pub fn snippet(&self) -> &str {
        &self.snippet
    }

    /// Relevance score (higher is better).
    #[must_use]
    pub fn score(&self) -> f64 {
        self.score
    }

    /// Chunk ordinal within the source.
    #[must_use]
    pub const fn chunk_index(&self) -> u32 {
        self.chunk_index
    }
}
