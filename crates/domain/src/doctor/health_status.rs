//! [`HealthStatus`] aggregate classification.

/// Overall health derived from check severities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HealthStatus {
    /// All checks passed.
    Healthy,
    /// At least one warning, no failures.
    Degraded,
    /// At least one failure.
    Unhealthy,
}
