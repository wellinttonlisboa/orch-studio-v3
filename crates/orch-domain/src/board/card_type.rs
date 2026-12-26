//! [`CardType`] — orchestration work category.

/// Feature delivery, defect fix, or production hotfix track.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CardType {
    /// Planned product work (default).
    #[default]
    Feature,
    /// Corrective work for a defect.
    Bug,
    /// Expedited production fix with postmortem.
    Hotfix,
    /// Maintenance or hygiene work without a product spec.
    Chore,
}

impl CardType {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Feature => "feature",
            Self::Bug => "bug",
            Self::Hotfix => "hotfix",
            Self::Chore => "chore",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "feature" => Some(Self::Feature),
            "bug" => Some(Self::Bug),
            "hotfix" => Some(Self::Hotfix),
            "chore" => Some(Self::Chore),
            _ => None,
        }
    }
}
