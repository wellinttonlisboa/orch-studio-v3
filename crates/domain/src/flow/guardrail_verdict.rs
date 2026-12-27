//! [`GuardrailVerdict`] outcome for a single check.

/// Result severity for a guardrail check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GuardrailVerdict {
    /// Check passed.
    Pass,
    /// Non-blocking warning.
    Warn,
    /// Blocks the gated transition until resolved or overridden.
    Block,
}

impl GuardrailVerdict {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Warn => "warn",
            Self::Block => "block",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "pass" => Some(Self::Pass),
            "warn" => Some(Self::Warn),
            "block" => Some(Self::Block),
            _ => None,
        }
    }

    /// Whether this verdict prevents a transition without override.
    #[must_use]
    pub const fn is_blocking(self) -> bool {
        matches!(self, Self::Block)
    }
}
