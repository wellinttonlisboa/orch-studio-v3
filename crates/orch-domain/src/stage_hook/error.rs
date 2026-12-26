//! [`StageHookError`] for deterministic stage hooks.

use thiserror::Error;

/// Domain validation failures for stage hooks.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum StageHookError {
    /// Invalid hook identifier.
    #[error("invalid stage hook id: {0}")]
    InvalidHookId(String),
    /// Field validation failed.
    #[error("invalid stage hook: {0}")]
    InvalidHook(String),
    /// Execution record validation failed.
    #[error("invalid stage hook execution: {0}")]
    InvalidExecution(String),
}
