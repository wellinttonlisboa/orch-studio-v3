//! [`AgentCapabilityProfile`] combines flags with probe metadata.

use super::capabilities::AgentCapabilities;
use super::capability_source::CapabilitySource;

/// Capability flags plus how they were determined.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentCapabilityProfile {
    capabilities: AgentCapabilities,
    source: CapabilitySource,
    probed_at: Option<String>,
}

impl AgentCapabilityProfile {
    /// Full profile.
    #[must_use]
    pub const fn new(
        capabilities: AgentCapabilities,
        source: CapabilitySource,
        probed_at: Option<String>,
    ) -> Self {
        Self { capabilities, source, probed_at }
    }

    /// Declared fallback without probe timestamp.
    #[must_use]
    pub const fn declared_fallback(capabilities: AgentCapabilities) -> Self {
        Self::new(capabilities, CapabilitySource::DeclaredFallback, None)
    }

    /// Capability bitflags.
    #[must_use]
    pub const fn capabilities(&self) -> AgentCapabilities {
        self.capabilities
    }

    /// Probe provenance.
    #[must_use]
    pub const fn source(&self) -> CapabilitySource {
        self.source
    }

    /// RFC3339 instant when probing succeeded.
    #[must_use]
    pub fn probed_at(&self) -> Option<&str> {
        self.probed_at.as_deref()
    }
}
