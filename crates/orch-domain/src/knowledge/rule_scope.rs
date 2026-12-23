//! [`RuleScope`] enumeration.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuleScope {
    Project,
    Workspace,
    Global,
}

impl RuleScope {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Workspace => "workspace",
            Self::Global => "global",
        }
    }

    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "project" => Some(Self::Project),
            "workspace" => Some(Self::Workspace),
            "global" => Some(Self::Global),
            _ => None,
        }
    }
}
