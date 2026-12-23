//! [`RagConfig`] value object.

use super::error::RagError;

/// Per-project RAG indexing configuration persisted under `.orch-v3/rag/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RagConfig {
    enabled: bool,
    chunk_size: u32,
    chunk_overlap: u32,
    include_globs: Vec<String>,
    exclude_globs: Vec<String>,
}

impl RagConfig {
    /// Default configuration: disabled with common documentation globs.
    #[must_use]
    pub fn default_disabled() -> Self {
        Self {
            enabled: false,
            chunk_size: 800,
            chunk_overlap: 120,
            include_globs: vec![
                "**/*.md".to_owned(),
                "**/*.txt".to_owned(),
                "**/*.rst".to_owned(),
            ],
            exclude_globs: vec![
                "**/.git/**".to_owned(),
                "**/node_modules/**".to_owned(),
                "**/target/**".to_owned(),
            ],
        }
    }

    /// Builds configuration with validation.
    pub fn new(
        enabled: bool,
        chunk_size: u32,
        chunk_overlap: u32,
        include_globs: Vec<String>,
        exclude_globs: Vec<String>,
    ) -> Result<Self, RagError> {
        if chunk_size == 0 || chunk_size <= chunk_overlap {
            return Err(RagError::InvalidChunkSizing);
        }
        for glob in include_globs.iter().chain(exclude_globs.iter()) {
            if glob.trim().is_empty() {
                return Err(RagError::InvalidGlob(glob.clone()));
            }
        }
        Ok(Self { enabled, chunk_size, chunk_overlap, include_globs, exclude_globs })
    }

    /// Whether indexing and search are active for the project.
    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.enabled
    }

    /// Maximum characters per indexed chunk.
    #[must_use]
    pub const fn chunk_size(&self) -> u32 {
        self.chunk_size
    }

    /// Overlap between consecutive chunks in characters.
    #[must_use]
    pub const fn chunk_overlap(&self) -> u32 {
        self.chunk_overlap
    }

    /// Globs selecting project files to index (in addition to knowledge).
    #[must_use]
    pub fn include_globs(&self) -> &[String] {
        &self.include_globs
    }

    /// Globs excluding paths from indexing.
    #[must_use]
    pub fn exclude_globs(&self) -> &[String] {
        &self.exclude_globs
    }

    /// Returns a copy with the enabled flag toggled.
    pub fn with_enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }
}