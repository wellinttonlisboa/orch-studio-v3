//! Outbound read model.

use orch_domain::DetectedAgent;

/// Detection snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectInstalledAgentsOutput {
    /// Probes ordered by each kind's `ordinal`.
    pub agents: Vec<DetectedAgent>,
}
