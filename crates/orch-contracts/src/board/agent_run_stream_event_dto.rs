//! Agent run streaming event for Tauri IPC clients.

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri_specta::Event;

use super::agent_run_event_dto::AgentRunEventDto;

/// Payload for agent run events forwarded to the desktop shell.
#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[tauri_specta(event_name = "agent-run-event")]
pub struct AgentRunStreamEventDto {
    /// Project scope.
    pub project_id: String,
    /// Card scope.
    pub card_id: String,
    /// Run identifier.
    pub run_id: String,
    /// Event body.
    pub event: AgentRunEventDto,
}
