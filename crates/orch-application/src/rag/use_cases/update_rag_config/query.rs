//! Query input.

/// Replaces RAG configuration for a project.
pub struct UpdateRagConfigQuery {
    /// Registered project id.
    pub project_id: String,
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
