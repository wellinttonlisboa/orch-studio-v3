//! [`StageAgentChoice`].

use super::agent_profile_slug::AgentProfileSlug;
use crate::AgentKindSlug;

/// Who a person picked for a stage. What is left out is decided by the next level.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StageAgentChoice {
    /// Agent profile: role, instructions, model, and permissions.
    pub profile: Option<AgentProfileSlug>,
    /// CLI that runs it, when not the one of the profile.
    pub provider: Option<AgentKindSlug>,
}

impl StageAgentChoice {
    /// Whether nothing was picked.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.profile.is_none() && self.provider.is_none()
    }

    /// Fills what was left out with the pick of the level below. Another agent brings its own
    /// CLI, so the CLI below holds only when the agent does.
    #[must_use]
    pub fn over(&self, below: &Self) -> Self {
        let provider = match (&self.provider, &self.profile) {
            (Some(own), _) => Some(own.clone()),
            (None, None) => below.provider.clone(),
            (None, Some(_)) => None,
        };
        Self { profile: self.profile.clone().or_else(|| below.profile.clone()), provider }
    }
}
