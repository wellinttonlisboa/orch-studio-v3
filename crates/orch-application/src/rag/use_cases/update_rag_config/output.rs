//! Query output.

use orch_domain::RagConfig;

/// Saved configuration.
pub struct UpdateRagConfigOutput {
    /// Persisted config.
    pub config: RagConfig,
}
