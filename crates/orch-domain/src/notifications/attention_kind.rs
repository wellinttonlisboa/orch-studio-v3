//! [`AttentionKind`] discriminant for feed items.

use super::error::NotificationError;

/// Source category for a "needs you" attention row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttentionKind {
    /// Required approval still pending.
    PendingApproval,
    /// Blocking agent question still open.
    BlockingQuestion,
    /// Card gate evaluation is blocking progress.
    BlockedGate,
}

impl AttentionKind {
    /// Stable snake_case token.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::PendingApproval => "pending_approval",
            Self::BlockingQuestion => "blocking_question",
            Self::BlockedGate => "blocked_gate",
        }
    }

    /// Parses a persisted or API kind token.
    pub fn from_str_token(raw: &str) -> Result<Self, NotificationError> {
        match raw {
            "pending_approval" => Ok(Self::PendingApproval),
            "blocking_question" => Ok(Self::BlockingQuestion),
            "blocked_gate" => Ok(Self::BlockedGate),
            other => Err(NotificationError::InvalidAttentionKind(other.to_owned())),
        }
    }
}
