//! [`StageHookError`] for deterministic stage hooks.

use thiserror::Error;

/// Domain validation failures for stage hooks.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum StageHookError {
    /// Invalid hook identifier.
    #[error("request.invalid_id: {0}")]
    InvalidHookId(String),
    /// Field validation failed.
    #[error("stage_hook.invalid_{0}")]
    InvalidHook(String),
    /// Execution record validation failed.
    #[error("stage_hook.invalid_execution")]
    InvalidExecution(String),
}
