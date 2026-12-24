//! Query for [`super::handler::GetCardRolloutHandler`].

/// Loads rollout state for a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetCardRolloutQuery {
    /// Owning project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
}
