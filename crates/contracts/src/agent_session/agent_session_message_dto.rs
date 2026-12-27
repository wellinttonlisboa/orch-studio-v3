//! Single agent session message on the wire.

use domain::AgentSessionMessage;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::message_attachment_dto::MessageAttachmentDto;
use crate::knowledge::RecalledPieceDto;

/// One message in a free-form session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentSessionMessageDto {
    /// Role token (`user`, `assistant`, `system`).
    pub role: String,
    /// Message body.
    pub content: String,
    /// Created at (Unix ms).
    pub created_at_unix_ms: i64,
    /// The run that this message began, or that answered with it.
    pub run_id: Option<String>,
    /// What came with it.
    pub attachments: Vec<MessageAttachmentDto>,
    /// What the agent was reminded of with it.
    pub recalled: Vec<RecalledPieceDto>,
}

impl From<AgentSessionMessage> for AgentSessionMessageDto {
    fn from(value: AgentSessionMessage) -> Self {
        let recalled = value.recalled().iter().cloned().map(Into::into).collect();
        Self {
            role: value.role().as_str().to_owned(),
            content: value.content().to_owned(),
            created_at_unix_ms: value.created_at_unix_ms(),
            run_id: value.run_id().map(|id| id.as_str().to_owned()),
            attachments: value.attachments().iter().cloned().map(Into::into).collect(),
            recalled,
        }
    }
}
