//! Query output.

use orch_domain::McpRagExposure;

/// Saved exposure policy.
/// Result payload.
pub struct SetMcpRagExposureOutput {
    /// Persisted flags.
    pub exposure: McpRagExposure,
}
