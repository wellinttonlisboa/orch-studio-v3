//! [`TestLevel`] — test pyramid tier.

/// Orchestrated test tier collected during guided review.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TestLevel {
    /// Fast isolated tests.
    Unit,
    /// Cross-module or service tests.
    Integration,
    /// End-to-end UI or journey tests.
    E2e,
}

impl TestLevel {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unit => "unit",
            Self::Integration => "integration",
            Self::E2e => "e2e",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "unit" => Some(Self::Unit),
            "integration" => Some(Self::Integration),
            "e2e" => Some(Self::E2e),
            _ => None,
        }
    }

    /// Default tiers collected for a workspace review.
    #[must_use]
    pub const fn all_ordered() -> &'static [Self] {
        &[Self::Unit, Self::Integration, Self::E2e]
    }
}
