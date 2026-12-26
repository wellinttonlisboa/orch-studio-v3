//! [`EffectiveAgentProfile`] resolved profile for a project context.

use super::aggregate::AgentProfile;
use super::effective_profile_source::EffectiveProfileSource;

/// Global profile after optional per-project merge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectiveAgentProfile {
    profile: AgentProfile,
    source: EffectiveProfileSource,
}

impl EffectiveAgentProfile {
    /// Wraps a global profile without changes.
    #[must_use]
    pub fn from_global(global: &AgentProfile, source: EffectiveProfileSource) -> Self {
        Self { profile: global.clone(), source }
    }

    /// Wraps a merged profile.
    #[must_use]
    pub fn from_profile(profile: AgentProfile, source: EffectiveProfileSource) -> Self {
        Self { profile, source }
    }

    #[must_use]
    /// Returns `profile`.
    pub fn profile(&self) -> &AgentProfile {
        &self.profile
    }

    #[must_use]
    /// Returns `into_profile`.
    pub fn into_profile(self) -> AgentProfile {
        self.profile
    }

    #[must_use]
    /// Returns `source`.
    pub const fn source(&self) -> EffectiveProfileSource {
        self.source
    }
}
