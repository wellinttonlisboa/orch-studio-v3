//! [`AgentSessionMessageRole`] for transcript rows.

use super::error::AgentSessionError;

/// Speaker role in a free-form agent session transcript.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AgentSessionMessageRole {
    /// End-user prompt.
    User,
    /// Model / CLI stdout content.
    Assistant,
    /// System prompt or notice.
    System,
}

impl AgentSessionMessageRole {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::System => "system",
        }
    }

    /// Parses a persisted or wire role token.
    pub fn from_str_token(raw: &str) -> Result<Self, AgentSessionError> {
        match raw {
            "user" => Ok(Self::User),
            "assistant" => Ok(Self::Assistant),
            "system" => Ok(Self::System),
            other => Err(AgentSessionError::InvalidMessageRole(other.to_owned())),
        }
    }
}
