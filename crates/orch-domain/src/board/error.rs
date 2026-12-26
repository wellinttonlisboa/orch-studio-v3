//! Board bounded-context errors.

use thiserror::Error;

/// Errors for board and card invariants.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum BoardError {
    /// Card id validation failed.
    #[error("invalid card id: {0}")]
    InvalidCardId(String),

    /// Empty card title.
    #[error("invalid card title: {0}")]
    InvalidCardTitle(String),

    /// Duplicate card id on the same board.
    #[error("duplicate card id on board: {0}")]
    DuplicateCardId(String),

    /// Card id not present on the board.
    #[error("card not found: {0}")]
    CardNotFound(String),

    /// Target stage is skipped for this card's type and size.
    #[error("inactive card stage {stage} for type {card_type} and size {card_size}")]
    InactiveCardStage {
        /// Requested stage token.
        stage: &'static str,
        /// Card type token.
        card_type: &'static str,
        /// Card size token.
        card_size: &'static str,
    },

    /// Rollout percentage outside `0..=100`.
    #[error("invalid rollout percentage: {0}")]
    InvalidRolloutPercentage(u8),

    /// Pipeline URL is missing or not HTTP(S).
    #[error("invalid rollout pipeline url: {0}")]
    InvalidRolloutPipelineUrl(String),

    /// Homolog → production promotion prerequisites were not met.
    #[error("rollout promotion blocked: {0}")]
    RolloutPromotionBlocked(String),

    /// Label group id validation failed.
    #[error("invalid label group id: {0}")]
    InvalidLabelGroupId(String),

    /// Label group name validation failed.
    #[error("invalid label group name: {0}")]
    InvalidLabelGroupName(String),

    /// Card label id validation failed.
    #[error("invalid card label id: {0}")]
    InvalidCardLabelId(String),

    /// Card label name validation failed.
    #[error("invalid card label name: {0}")]
    InvalidCardLabelName(String),

    /// Card label swatch validation failed.
    #[error("invalid card label swatch: {0}")]
    InvalidCardLabelSwatch(String),

    /// A card moves by hand one stage ahead or back to an earlier one.
    #[error("invalid card stage transition from {from} to {to}")]
    InvalidCardStageTransition {
        /// Current stage token.
        from: &'static str,
        /// Requested stage token.
        to: &'static str,
    },

    /// Only a card in release goes to production or is delivered.
    #[error("card is not in release")]
    NotInRelease,

    /// A card is delivered from production, not from homologation.
    #[error("card is not in production")]
    NotInProduction,
}
