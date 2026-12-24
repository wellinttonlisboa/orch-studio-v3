//! Output for [`super::handler::UpdateCardRolloutValidationHandler`].

use orch_domain::CardRolloutRecord;

/// Saved rollout after validation update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateCardRolloutValidationOutput {
    /// Updated rollout aggregate.
    pub record: CardRolloutRecord,
}
