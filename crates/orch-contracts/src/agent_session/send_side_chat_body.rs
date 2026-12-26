//! Send side chat message body.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Side chat composer payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SendSideChatBody {
    /// User message.
    pub content: String,
}
