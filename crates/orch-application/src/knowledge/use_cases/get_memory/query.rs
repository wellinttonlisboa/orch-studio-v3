//! Query input.

/// Loads a memory by id.
pub struct GetMemoryQuery {
    /// Registered project id.
    pub project_id: String,
    /// Memory id slug.
    pub memory_id: String,
}
