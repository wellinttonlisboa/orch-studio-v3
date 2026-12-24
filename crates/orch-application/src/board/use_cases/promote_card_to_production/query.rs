//! Query for [`super::handler::PromoteCardToProductionHandler`].

/// Promotes a card from homolog to production after validations pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromoteCardToProductionQuery {
    /// Owning project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
}
