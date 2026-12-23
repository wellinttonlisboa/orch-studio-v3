//! Quality metrics validation failures.

/// Errors raised by quality metrics value objects.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum QualityError {
    /// Invalid metric identifier.
    #[error("invalid session metric id: {0}")]
    InvalidMetricId(String),
    /// Invalid gate verdict token.
    #[error("invalid gate verdict: {0}")]
    InvalidGateVerdict(String),
}
