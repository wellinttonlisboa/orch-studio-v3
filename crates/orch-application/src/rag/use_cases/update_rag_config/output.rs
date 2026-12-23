//! Query output.

use orch_domain::RagConfig;

/// Saved configuration.
/// Result payload.
pub struct UpdateRagConfigOutput {
    /// Persisted config.
    pub config: RagConfig,
}
