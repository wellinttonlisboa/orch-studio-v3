//! [`RewindMode`] — how far a rewind applies.

/// Rewind scope for a checkpoint restore.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RewindMode {
    /// Truncate conversation transcript only.
    ConversationOnly,
    /// Truncate transcript and restore files from snapshot.
    ConversationAndFiles,
}

impl RewindMode {
    /// Parses API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "conversation_only" => Some(Self::ConversationOnly),
            "conversation_and_files" => Some(Self::ConversationAndFiles),
            _ => None,
        }
    }

    /// Wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ConversationOnly => "conversation_only",
            Self::ConversationAndFiles => "conversation_and_files",
        }
    }
}
