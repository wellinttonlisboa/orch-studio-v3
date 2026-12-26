//! Side chat message wire type.

use orch_domain::SideChatMessage;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Side thread message row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SideChatMessageDto {
    /// Role token.
    pub role: String,
    /// Body.
    pub content: String,
    /// Created at Unix ms.
    pub created_at_unix_ms: i64,
}

impl From<SideChatMessage> for SideChatMessageDto {
    fn from(value: SideChatMessage) -> Self {
        Self {
            role: value.role.as_str().to_owned(),
            content: value.content,
            created_at_unix_ms: value.created_at_unix_ms,
        }
    }
}
