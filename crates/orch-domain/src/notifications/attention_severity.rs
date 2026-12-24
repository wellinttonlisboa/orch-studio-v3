//! [`AttentionSeverity`] for prioritizing feed rows.

use super::error::NotificationError;

/// Relative urgency for an attention item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttentionSeverity {
    /// Informational follow-up.
    Info,
    /// Needs action soon.
    Warning,
    /// Blocking or time-sensitive.
    Critical,
}

impl AttentionSeverity {
    /// Stable snake_case token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Critical => "critical",
        }
    }

    /// Parses a wire token.
    pub fn from_str_token(raw: &str) -> Result<Self, NotificationError> {
        match raw {
            "info" => Ok(Self::Info),
            "warning" => Ok(Self::Warning),
            "critical" => Ok(Self::Critical),
            other => Err(NotificationError::InvalidAttentionSeverity(other.to_owned())),
        }
    }
}
