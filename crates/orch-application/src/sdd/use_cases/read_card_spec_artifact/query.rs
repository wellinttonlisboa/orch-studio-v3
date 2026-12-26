//! Query for reading a spec artifact.

/// Reads one artifact path.
pub struct ReadCardSpecArtifactQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Relative artifact path.
    pub relative_path: String,
}
