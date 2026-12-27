//! [`ReviewFindingSeverity`] — impact class for a review finding.

/// Severity of a structured review finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReviewFindingSeverity {
    /// Must be fixed before ship.
    Blocker,
    /// Significant issue; should be fixed or explicitly waived.
    Major,
    /// Moderate issue.
    Minor,
    /// Style or polish.
    Nit,
}

impl ReviewFindingSeverity {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Blocker => "blocker",
            Self::Major => "major",
            Self::Minor => "minor",
            Self::Nit => "nit",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "blocker" => Some(Self::Blocker),
            "major" => Some(Self::Major),
            "minor" => Some(Self::Minor),
            "nit" => Some(Self::Nit),
            _ => None,
        }
    }
}
