//! Query output.

use orch_domain::McpProbeResult;

/// Probe outcome.
/// Result payload.
pub struct ProbeMcpServerOutput {
    /// Initialize + tools/list summary.
    pub result: McpProbeResult,
}
