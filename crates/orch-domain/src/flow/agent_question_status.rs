//! [`AgentQuestionStatus`] lifecycle.

use super::error::FlowError;

/// Agent-posed question state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AgentQuestionStatus {
    /// Awaiting user answer.
    Open,
    /// User supplied an answer.
    Answered,
    /// User dismissed without answering.
    Dismissed,
}

impl AgentQuestionStatus {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Answered => "answered",
            Self::Dismissed => "dismissed",
        }
    }

    /// Parses a persisted status token.
    pub fn from_str_token(raw: &str) -> Result<Self, FlowError> {
        match raw {
            "open" => Ok(Self::Open),
            "answered" => Ok(Self::Answered),
            "dismissed" => Ok(Self::Dismissed),
            other => Err(FlowError::InvalidAgentQuestionStatus(other.to_owned())),
        }
    }
}
