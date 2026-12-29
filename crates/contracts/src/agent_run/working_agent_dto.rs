//! Working agent DTO.

use application::agent_run::use_cases::WorkingAgent;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::agent_run_dto::AgentRunSnapshotDto;

/// An agent at work, in any project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct WorkingAgentDto {
    /// Its run.
    pub run: AgentRunSnapshotDto,
    /// Id of the project.
    pub project_id: String,
    /// Name of the project.
    pub project_name: String,
    /// Name of the card or of the conversation.
    pub title: String,
    /// Whether it may change the files in the folder of the project itself.
    pub in_project_folder: bool,
    /// What it is doing now, as a stable code, when the last item tells it.
    #[serde(default)]
    pub doing: Option<String>,
}

impl From<WorkingAgent> for WorkingAgentDto {
    fn from(value: WorkingAgent) -> Self {
        Self {
            run: value.run.into(),
            project_id: value.project_id,
            project_name: value.project_name,
            title: value.title,
            in_project_folder: value.in_project_folder,
            doing: value.doing,
        }
    }
}
