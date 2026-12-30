//! [`ItemOrigin`].

use super::registry_layer::RegistryLayer;

/// Where an effective item comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemOrigin {
    /// Local project override.
    Project,
    /// A git registry layer.
    Layer(RegistryLayer),
}

impl ItemOrigin {
    /// Wire id. Organization is `organization` in the UI; lockfiles still use `org`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Layer(RegistryLayer::Organization) => "organization",
            Self::Layer(RegistryLayer::User) => "user",
            Self::Layer(RegistryLayer::Workspace) => "workspace",
        }
    }

    /// Rank used by precedence. Project is highest.
    #[must_use]
    pub const fn rank(self) -> u8 {
        match self {
            Self::Project => 4,
            Self::Layer(layer) => layer.rank(),
        }
    }
}
