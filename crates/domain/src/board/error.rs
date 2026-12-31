//! Board bounded-context errors.

use thiserror::Error;

/// Errors for board and card invariants.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum BoardError {
    /// Card id validation failed.
    #[error("request.invalid_id: {0}")]
    InvalidCardId(String),

    /// Short display id validation failed.
    #[error("request.invalid_id: {0}")]
    InvalidCardHumanId(String),

    /// Empty card title.
    #[error("request.invalid_name")]
    InvalidCardTitle(String),

    /// Follow-up id validation failed.
    #[error("request.invalid_id: {0}")]
    InvalidFollowUpId(String),

    /// A follow-up without words.
    #[error("request.invalid_value")]
    EmptyFollowUp,

    /// Duplicate card id on the same board.
    #[error("card.duplicated: {0}")]
    DuplicateCardId(String),

    /// Card id not present on the board.
    #[error("card.not_found: {0}")]
    CardNotFound(String),

    /// The size of a card stays once the work on it began.
    #[error("card.size_settled: {0}")]
    CardSizeSettled(String),

    /// Rollout percentage outside `0..=100`.
    #[error("request.invalid_value: {0}")]
    InvalidRolloutPercentage(u8),

    /// Pipeline URL is missing or not HTTP(S).
    #[error("rollout.invalid_address: {0}")]
    InvalidRolloutPipelineUrl(String),

    /// Homolog → production promotion prerequisites were not met.
    #[error("rollout.{0}")]
    RolloutPromotionBlocked(String),

    /// Label group id validation failed.
    #[error("request.invalid_id: {0}")]
    InvalidLabelGroupId(String),

    /// Label group name validation failed.
    #[error("request.invalid_name")]
    InvalidLabelGroupName(String),

    /// Card label id validation failed.
    #[error("request.invalid_id: {0}")]
    InvalidCardLabelId(String),

    /// Card label name validation failed.
    #[error("request.invalid_name")]
    InvalidCardLabelName(String),

    /// Card label swatch validation failed.
    #[error("label.invalid_color: {0}")]
    InvalidCardLabelSwatch(String),

    /// A card moves by hand one stage ahead or back to an earlier one.
    #[error("card.stage_not_reachable: {to}")]
    InvalidCardStageTransition {
        /// Current stage token.
        from: &'static str,
        /// Requested stage token.
        to: &'static str,
    },

    /// Only a card in release goes to production or is delivered.
    #[error("rollout.not_in_release")]
    NotInRelease,

    /// A card is delivered from production, not from homologation.
    #[error("rollout.not_in_production")]
    NotInProduction,
}
