//! [`RegistryLayer`].

use super::registry_error::RegistryError;

/// Git registry layer. Project overrides are local and are not a git layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RegistryLayer {
    /// Shared by the organization.
    Organization,
    /// Personal registry of the user.
    User,
    /// Shared by a workspace of projects.
    Workspace,
}

impl RegistryLayer {
    /// Precedence rank: higher wins. Organization is lowest among git layers.
    #[must_use]
    pub const fn rank(self) -> u8 {
        match self {
            Self::Organization => 1,
            Self::User => 2,
            Self::Workspace => 3,
        }
    }

    /// Lockfile id. Organization is stored as `org`.
    #[must_use]
    pub const fn lock_id(self) -> &'static str {
        match self {
            Self::Organization => "org",
            Self::User => "user",
            Self::Workspace => "workspace",
        }
    }

    /// Parses a lockfile or API layer id. `org` and `organization` both mean Organization.
    pub fn parse(raw: &str) -> Result<Self, RegistryError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "org" | "organization" => Ok(Self::Organization),
            "user" => Ok(Self::User),
            "workspace" => Ok(Self::Workspace),
            other => Err(RegistryError::InvalidLayer(other.to_owned())),
        }
    }
}
