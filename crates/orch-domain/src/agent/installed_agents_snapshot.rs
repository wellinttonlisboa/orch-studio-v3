//! [`InstalledAgentsSnapshot`] cache value.

use super::detected_agent::DetectedAgent;

/// Latest agent detection snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledAgentsSnapshot {
    detected_at: String,
    agents: Vec<DetectedAgent>,
}

impl InstalledAgentsSnapshot {
    /// Builds a snapshot.
    #[must_use]
    pub fn new(detected_at: String, agents: Vec<DetectedAgent>) -> Self {
        Self { detected_at, agents }
    }

    /// RFC3339 detection instant.
    #[must_use]
    pub fn detected_at(&self) -> &str {
        &self.detected_at
    }

    /// Detected agents ordered by kind ordinal.
    #[must_use]
    pub fn agents(&self) -> &[DetectedAgent] {
        &self.agents
    }

    /// Whether meaningful fields differ from another snapshot.
    #[must_use]
    pub fn materially_differs_from(&self, other: &Self) -> bool {
        if self.detected_at == other.detected_at && self.agents.len() == other.agents.len() {
            return self.agents.iter().zip(other.agents.iter()).any(|(a, b)| a != b);
        }
        true
    }
}
