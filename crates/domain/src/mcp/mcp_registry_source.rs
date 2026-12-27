//! [`McpRegistrySource`].

/// Where a server of the registry comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpRegistrySource {
    /// A package of npm.
    Npm,
    /// A package of `PyPI`.
    Pypi,
    /// A container image.
    Docker,
    /// It runs somewhere else.
    Remote,
}

impl McpRegistrySource {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Npm => "npm",
            Self::Pypi => "pypi",
            Self::Docker => "docker",
            Self::Remote => "remote",
        }
    }
}
