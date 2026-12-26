//! Output for listing card spec artifacts.

use orch_domain::SpecArtifactEntry;

/// Listed spec-kit artifacts.
pub struct ListCardSpecsOutput {
    /// Relative paths under the card spec root.
    pub artifacts: Vec<SpecArtifactEntry>,
}
