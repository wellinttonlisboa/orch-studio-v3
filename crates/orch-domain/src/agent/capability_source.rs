//! [`CapabilitySource`] for probed vs fallback capability data.

/// Where capability flags originated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CapabilitySource {
    /// Parsed from CLI `--help` / subcommand output.
    Probed,
    /// Adapter defaults when probing failed or timed out.
    DeclaredFallback,
}

impl CapabilitySource {
    /// Stable token for transport mappers.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Probed => "probed",
            Self::DeclaredFallback => "declared_fallback",
        }
    }
}
