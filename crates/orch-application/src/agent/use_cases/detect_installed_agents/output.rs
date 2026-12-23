//! Outbound read model.

use orch_domain::DetectedAgent;

/// Detection snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectInstalledAgentsOutput {
    /// RFC3339 detection instant.
    pub detected_at: String,
    /// Probes ordered by each kind's `ordinal`.
    pub agents: Vec<DetectedAgent>,
}
