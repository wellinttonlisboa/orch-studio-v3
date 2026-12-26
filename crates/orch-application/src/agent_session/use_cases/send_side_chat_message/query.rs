//! Send side chat message command.

/// Appends a user side message (does not mutate main session).
pub struct SendSideChatMessageQuery {
    /// Session id.
    pub session_id: String,
    /// User message body.
    pub content: String,
}
