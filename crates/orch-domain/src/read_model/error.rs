//! Read-model domain errors.

use thiserror::Error;

/// Validation failures for the workspace read model.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ReadModelError {
    /// Search hit kind token was invalid.
    #[error("invalid search hit kind: {0}")]
    InvalidSearchHitKind(String),
}
