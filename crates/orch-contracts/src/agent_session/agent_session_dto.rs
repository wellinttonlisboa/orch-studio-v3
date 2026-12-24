//! Persisted agent session on the wire.

use orch_domain::AgentSession;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::agent_session_message_dto::AgentSessionMessageDto;

/// Agent session document exposed over HTTP / IPC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentSessionDto {
    /// Session id.
    pub id: String,
    /// Owning project id.
    pub project_id: String,
    /// Display title.
    pub title: String,
    /// Configured provider slug.
    pub provider_slug: String,
    /// Lifecycle status token.
    pub status: String,
    /// Conversation transcript.
    pub messages: Vec<AgentSessionMessageDto>,
    /// Created at (Unix ms).
    pub created_at_unix_ms: i64,
    /// Last updated at (Unix ms).
    pub updated_at_unix_ms: i64,
}

impl From<AgentSession> for AgentSessionDto {
    fn from(value: AgentSession) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            project_id: value.project_id().as_str().to_owned(),
            title: value.title().to_owned(),
            provider_slug: value.provider_slug().to_owned(),
            status: value.status().as_str().to_owned(),
            messages: value.messages().iter().cloned().map(Into::into).collect(),
            created_at_unix_ms: value.created_at_unix_ms(),
            updated_at_unix_ms: value.updated_at_unix_ms(),
        }
    }
}
