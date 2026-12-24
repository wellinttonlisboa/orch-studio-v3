//! Output for [`super::handler::CompleteCardReleaseHandler`].

use orch_domain::{Card, CardRolloutRecord};

/// Card marked done after release artifacts are written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompleteCardReleaseOutput {
    /// Updated card in `done` status.
    pub card: Card,
    /// Saved rollout aggregate.
    pub record: CardRolloutRecord,
}
