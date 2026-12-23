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

    /// Illegal status transition.
    #[error("invalid card status transition from {from} to {to}")]
    InvalidCardStatusTransition {
        /// Current status label.
        from: &'static str,
        /// Requested status label.
        to: &'static str,
    },

    /// Duplicate card id on the same board.
    #[error("duplicate card id on board: {0}")]
    DuplicateCardId(String),

    /// Card id not present on the board.
    #[error("card not found: {0}")]
    CardNotFound(String),
}
