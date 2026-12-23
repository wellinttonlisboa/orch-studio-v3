//! Query output.

use orch_domain::McpRagExposure;

/// Saved exposure policy.
pub struct SetMcpRagExposureOutput {
    /// Persisted flags.
    pub exposure: McpRagExposure,
}
