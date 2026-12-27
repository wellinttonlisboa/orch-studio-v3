//! [`ReasoningEffort`] model reasoning depth.

use super::error::AgentProfileError;

/// Reasoning depth requested from the active model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReasoningEffort {
    /// Fastest / cheapest.
    Low,
    /// Balanced default.
    Medium,
    /// Deeper analysis.
    High,
    /// Maximum depth when supported.
    Max,
}

impl ReasoningEffort {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Max => "max",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Result<Self, AgentProfileError> {
        match raw {
            "low" => Ok(Self::Low),
            "medium" => Ok(Self::Medium),
            "high" => Ok(Self::High),
            "max" => Ok(Self::Max),
            other => Err(AgentProfileError::InvalidReasoningEffort(other.to_owned())),
        }
    }

    /// All efforts in UI order.
    #[must_use]
    pub const fn all_ordered() -> &'static [Self] {
        &[Self::Low, Self::Medium, Self::High, Self::Max]
    }
}
