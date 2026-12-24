//! Query for [`super::handler::ReconcileCardHandler`].

/// Loads reconciliation state for a project card.
pub struct ReconcileCardQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
}
