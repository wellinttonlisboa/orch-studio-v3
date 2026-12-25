//! [`EffectiveProfileSource`] inheritance marker for resolved profiles.

/// Whether a project view inherits the global profile or applies an override.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectiveProfileSource {
    /// Uses the global profile as-is.
    Inherited,
    /// Merges `.orch-v3/agents/<slug>.toml` overrides.
    ProjectOverride,
}

impl EffectiveProfileSource {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Inherited => "inherited",
            Self::ProjectOverride => "project_override",
        }
    }
}
