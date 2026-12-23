//! Installed agents snapshot transport contract.

use orch_domain::InstalledAgentsSnapshot;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::detected_agent_dto::DetectedAgentDto;

/// Detection snapshot for clients.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct InstalledAgentsSnapshotDto {
    /// RFC3339 detection instant.
    pub detected_at: String,
    /// Detected agents.
    pub agents: Vec<DetectedAgentDto>,
}

impl From<InstalledAgentsSnapshot> for InstalledAgentsSnapshotDto {
    fn from(value: InstalledAgentsSnapshot) -> Self {
        Self {
            detected_at: value.detected_at().to_owned(),
            agents: value.agents().iter().cloned().map(DetectedAgentDto::from).collect(),
        }
    }
}

impl From<&InstalledAgentsSnapshot> for InstalledAgentsSnapshotDto {
    fn from(value: &InstalledAgentsSnapshot) -> Self {
        Self {
            detected_at: value.detected_at().to_owned(),
            agents: value
                .agents()
                .iter()
                .map(|agent| DetectedAgentDto::from(agent.clone()))
                .collect(),
        }
    }
}
