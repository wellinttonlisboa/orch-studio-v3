//! Query output.

use orch_domain::McpRagExposure;

/// Exposure policy.
/// Result payload.
pub struct GetMcpRagExposureOutput {
    /// Tool exposure flags.
    pub exposure: McpRagExposure,
}
