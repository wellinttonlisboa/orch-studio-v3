//! [`VerificationError`] for verification bounded context.

use thiserror::Error;

/// Domain validation failures for verification gates and runs.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum VerificationError {
    /// Invalid gate identifier.
    #[error("invalid verification gate id: {0}")]
    InvalidGateId(String),
    /// Invalid run identifier.
    #[error("invalid verification run id: {0}")]
    InvalidRunId(String),
    /// Stop limit validation failed.
    #[error("invalid stop limits: {0}")]
    InvalidStopLimits(String),
    /// Gate field validation failed.
    #[error("invalid verification gate: {0}")]
    InvalidGate(String),
    /// Attempt field validation failed.
    #[error("invalid gate attempt: {0}")]
    InvalidAttempt(String),
}
