//! Quality metrics validation failures.

/// Errors raised by quality metrics value objects.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum QualityError {
    /// Invalid metric identifier.
    #[error("request.invalid_id: {0}")]
    InvalidMetricId(String),
    /// Invalid gate verdict token.
    #[error("request.invalid_value: {0}")]
    InvalidGateVerdict(String),
    /// Agent kind slug is missing or invalid.
    #[error("request.invalid_id: {0}")]
    InvalidAgentKindSlug(String),
    /// Cost must be finite and non-negative.
    #[error("request.invalid_value: {0}")]
    InvalidCostUsd(String),
}
