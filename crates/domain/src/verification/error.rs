//! [`VerificationError`] for verification bounded context.

use thiserror::Error;

/// Domain validation failures for verification gates and runs.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum VerificationError {
    /// Invalid gate identifier.
    #[error("request.invalid_id: {0}")]
    InvalidGateId(String),
    /// Invalid run identifier.
    #[error("request.invalid_id: {0}")]
    InvalidRunId(String),
    /// Stop limit validation failed.
    #[error("verification.invalid_{0}")]
    InvalidStopLimits(String),
    /// Gate field validation failed.
    #[error("verification.invalid_{0}")]
    InvalidGate(String),
    /// Attempt field validation failed.
    #[error("verification.invalid_attempt")]
    InvalidAttempt(String),
}
