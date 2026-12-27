//! [`DeploymentStatus`] — lifecycle of an environment deployment.

/// Recorded deployment lifecycle in a rollout environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DeploymentStatus {
    /// Record created; not yet deployed.
    #[default]
    Pending,
    /// Artifact deployed to the environment.
    Deployed,
    /// Deployment verified after checks.
    Verified,
    /// Deployment rolled back.
    RolledBack,
}

impl DeploymentStatus {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Deployed => "deployed",
            Self::Verified => "verified",
            Self::RolledBack => "rolled_back",
        }
    }

    /// Parses a wire token.
    #[must_use]
    pub fn from_str_token(token: &str) -> Option<Self> {
        match token.trim().to_ascii_lowercase().as_str() {
            "pending" => Some(Self::Pending),
            "deployed" => Some(Self::Deployed),
            "verified" => Some(Self::Verified),
            "rolled_back" => Some(Self::RolledBack),
            _ => None,
        }
    }

    /// Whether homolog promotion prerequisites treat the deployment as live.
    #[must_use]
    pub const fn satisfies_homolog_promotion(self) -> bool {
        matches!(self, Self::Deployed | Self::Verified)
    }
}
