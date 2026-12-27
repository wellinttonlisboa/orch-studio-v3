//! [`ConversationDefaults`].

use crate::AgentKindSlug;
use crate::agent_profile::PermissionCeiling;

/// Whether a new conversation gets a folder of its own when an agent already works in the project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeparateCopy {
    /// The person decides each time.
    Ask,
    /// Without asking.
    Always,
    /// It shares the folder, without asking.
    Never,
}

impl SeparateCopy {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::Always => "always",
            Self::Never => "never",
        }
    }

    /// Reads a token.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        [Self::Ask, Self::Always, Self::Never].into_iter().find(|own| own.as_str() == raw)
    }
}

/// How a new conversation begins. What is missing follows the next level.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ConversationDefaults {
    /// CLI that answers. Without any, the last one that was used.
    pub provider: Option<AgentKindSlug>,
    /// What it may do without asking.
    pub permission: Option<PermissionCeiling>,
    /// A folder of its own.
    pub separate_copy: Option<SeparateCopy>,
}

impl ConversationDefaults {
    /// These, with what is missing taken from the ones below.
    #[must_use]
    pub fn over(&self, below: &Self) -> Self {
        Self {
            provider: self.provider.clone().or_else(|| below.provider.clone()),
            permission: self.permission.or(below.permission),
            separate_copy: self.separate_copy.or(below.separate_copy),
        }
    }
}
