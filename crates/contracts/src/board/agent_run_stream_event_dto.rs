//! Agent run streaming event for SSE clients.

use serde::{Deserialize, Serialize};
use specta::Type;

use super::agent_run_event_dto::AgentRunEventDto;

/// Payload for agent run events forwarded to desktop clients.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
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
