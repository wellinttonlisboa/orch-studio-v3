//! [`RolloutEnvironment`] — homologation vs production target.

/// Deployment target environment for rollout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RolloutEnvironment {
    /// Homologation / staging.
    Homolog,
    /// Production.
    Production,
}

impl RolloutEnvironment {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Homolog => "homolog",
            Self::Production => "production",
        }
    }

    /// Parses a wire token.
    #[must_use]
    pub fn from_str_token(token: &str) -> Option<Self> {
        match token.trim().to_ascii_lowercase().as_str() {
            "homolog" => Some(Self::Homolog),
            "production" => Some(Self::Production),
            _ => None,
        }
    }
}
