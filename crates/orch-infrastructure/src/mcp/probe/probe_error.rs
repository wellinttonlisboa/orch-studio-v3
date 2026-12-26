//! [`ProbeError`].

use orch_domain::{McpProbeFailure, McpProbeResult};

/// Why a conversation with a server stopped.
#[derive(Debug)]
pub struct ProbeError {
    kind: McpProbeFailure,
    detail: String,
}

impl ProbeError {
    pub fn new(kind: McpProbeFailure, detail: impl ToString) -> Self {
        Self { kind, detail: detail.to_string() }
    }
}

impl From<ProbeError> for McpProbeResult {
    fn from(error: ProbeError) -> Self {
        Self::failure(error.kind, error.detail)
    }
}
