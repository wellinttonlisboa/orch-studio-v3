//! [`FlowGate`] transition targets evaluated before card moves.

use super::error::FlowError;

/// Board transition that runs guardrails before applying.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FlowGate {
    /// Entering the done column.
    CompleteCard,
}

impl FlowGate {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CompleteCard => "complete_card",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Result<Self, FlowError> {
        match raw {
            "complete_card" => Ok(Self::CompleteCard),
            other => Err(FlowError::UnknownFlowGate(other.to_owned())),
        }
    }
}
