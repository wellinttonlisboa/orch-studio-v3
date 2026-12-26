//! Command to write a spec artifact.

/// Writes artifact body to disk.
pub struct WriteCardSpecArtifactQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Relative path.
    pub relative_path: String,
    /// New contents.
    pub content: String,
}
