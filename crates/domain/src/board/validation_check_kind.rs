//! [`ValidationCheckKind`] — acceptance vs regression validation.

/// Kind of homolog validation checklist entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValidationCheckKind {
    /// Acceptance criterion from `spec.md`.
    Criterion,
    /// Regression smoke suite.
    Regression,
}

impl ValidationCheckKind {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Criterion => "criterion",
            Self::Regression => "regression",
        }
    }

    /// Parses a wire token.
    #[must_use]
    pub fn from_str_token(token: &str) -> Option<Self> {
        match token.trim().to_ascii_lowercase().as_str() {
            "criterion" => Some(Self::Criterion),
            "regression" => Some(Self::Regression),
            _ => None,
        }
    }
}
