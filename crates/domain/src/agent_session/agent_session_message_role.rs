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
    /// Where the agent was asked to sum the conversation up. Agents never read it.
    SumUp,
    /// Where the agent was asked for a summary that goes to another conversation. Later turns do not
    /// repeat it, and keep the answer.
    HandOff,
    /// Where the agent was asked what is worth to know the next time. Later turns repeat neither it
    /// nor its answer.
    Learn,
    /// Where the agent was asked how the conflicts of its copy could end. Later turns repeat neither
    /// it nor its answer.
    Merge,
}

impl AgentSessionMessageRole {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::System => "system",
            Self::SumUp => "sum_up",
            Self::HandOff => "hand_off",
            Self::Learn => "learn",
            Self::Merge => "merge",
        }
    }

    /// Parses a persisted or wire role token.
    pub fn from_str_token(raw: &str) -> Result<Self, AgentSessionError> {
        match raw {
            "user" => Ok(Self::User),
            "assistant" => Ok(Self::Assistant),
            "system" => Ok(Self::System),
            "sum_up" => Ok(Self::SumUp),
            "hand_off" => Ok(Self::HandOff),
            "learn" => Ok(Self::Learn),
            "merge" => Ok(Self::Merge),
            other => Err(AgentSessionError::InvalidMessageRole(other.to_owned())),
        }
    }
}
