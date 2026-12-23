//! Query input.

/// Deletes a memory by id.
pub struct DeleteMemoryQuery {
    /// Registered project id.
    pub project_id: String,
    /// Memory id slug.
    pub memory_id: String,
}
