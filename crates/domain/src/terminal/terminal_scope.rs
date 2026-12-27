//! [`TerminalScope`] — where a terminal session is anchored.

/// Session scope relative to workspace objects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalScope {
    /// Bound to a project (optional card).
    Project,
    /// Bound to a board card.
    Card,
    /// Ad-hoc working directory only.
    Generic,
}

impl TerminalScope {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Card => "card",
            Self::Generic => "generic",
        }
    }

    /// Parses a scope token.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "project" => Some(Self::Project),
            "card" => Some(Self::Card),
            "generic" => Some(Self::Generic),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TerminalScope;

    #[test]
    fn parse_accepts_generic_scope() {
        assert_eq!(TerminalScope::parse("generic"), Some(TerminalScope::Generic));
        assert_eq!(TerminalScope::parse("global"), None);
    }
}
