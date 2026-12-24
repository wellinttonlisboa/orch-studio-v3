//! Output for [`super::handler::GetCardRolloutHandler`].

use orch_domain::CardRolloutRecord;

/// Rollout aggregate and artifact presence flags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetCardRolloutOutput {
    /// Persisted rollout record (bootstrapped when missing).
    pub record: CardRolloutRecord,
    /// Whether `release.md` exists.
    pub has_release_markdown: bool,
    /// Whether `postmortem.md` exists.
    pub has_postmortem_markdown: bool,
    /// Whether this card is a hotfix (needs postmortem).
    pub requires_postmortem: bool,
}
