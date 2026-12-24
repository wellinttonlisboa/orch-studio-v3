//! Output for [`super::handler::PromoteCardToProductionHandler`].

use orch_domain::{Card, CardRolloutRecord};

/// Board card and rollout after promotion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromoteCardToProductionOutput {
    /// Updated card (now in production phase).
    pub card: Card,
    /// Saved rollout aggregate.
    pub record: CardRolloutRecord,
}
