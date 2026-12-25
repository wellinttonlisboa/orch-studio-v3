//! Lightweight operational counters shown on project hub cards.

/// Activity counters for a registered project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectHubOperationalCounts {
    active_cards: u32,
    vault_secret_count: u32,
    active_agent_sessions: u32,
}

impl ProjectHubOperationalCounts {
    /// All zeros.
    #[must_use]
    pub const fn zero() -> Self {
        Self { active_cards: 0, vault_secret_count: 0, active_agent_sessions: 0 }
    }

    /// Counter snapshot.
    #[must_use]
    pub const fn new(
        active_cards: u32,
        vault_secret_count: u32,
        active_agent_sessions: u32,
    ) -> Self {
        Self { active_cards, vault_secret_count, active_agent_sessions }
    }

    /// Non-done board cards currently in motion.
    #[must_use]
    pub const fn active_cards(&self) -> u32 {
        self.active_cards
    }

    /// Secrets stored in the project vault file (when configured).
    #[must_use]
    pub const fn vault_secret_count(&self) -> u32 {
        self.vault_secret_count
    }

    /// Active agent runs or sessions tied to the project.
    #[must_use]
    pub const fn active_agent_sessions(&self) -> u32 {
        self.active_agent_sessions
    }
}
