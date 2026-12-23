//! Query output.

use orch_domain::McpRagExposure;

/// Exposure policy.
pub struct GetMcpRagExposureOutput {
    /// Tool exposure flags.
    pub exposure: McpRagExposure,
}
