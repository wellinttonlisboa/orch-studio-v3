//! [`ItemKind`].

use super::registry_error::RegistryError;

/// Kind of item a registry publishes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ItemKind {
    /// Agent skill.
    Skill,
    /// Project rule.
    Rule,
    /// Executable hook.
    Hook,
    /// Workflow definition.
    Workflow,
    /// Agent profile.
    Profile,
}

impl ItemKind {
    /// Folder name in a registry repository.
    #[must_use]
    pub const fn folder(self) -> &'static str {
        match self {
            Self::Skill => "skills",
            Self::Rule => "rules",
            Self::Hook => "hooks",
            Self::Workflow => "workflows",
            Self::Profile => "profiles",
        }
    }

    /// Wire id.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Skill => "skill",
            Self::Rule => "rule",
            Self::Hook => "hook",
            Self::Workflow => "workflow",
            Self::Profile => "profile",
        }
    }

    /// Parses a wire id or folder name.
    pub fn parse(raw: &str) -> Result<Self, RegistryError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "skill" | "skills" => Ok(Self::Skill),
            "rule" | "rules" => Ok(Self::Rule),
            "hook" | "hooks" => Ok(Self::Hook),
            "workflow" | "workflows" => Ok(Self::Workflow),
            "profile" | "profiles" => Ok(Self::Profile),
            other => Err(RegistryError::InvalidKind(other.to_owned())),
        }
    }

    /// Every kind, in tab order.
    #[must_use]
    pub const fn all() -> [Self; 5] {
        [Self::Skill, Self::Rule, Self::Hook, Self::Workflow, Self::Profile]
    }
}
