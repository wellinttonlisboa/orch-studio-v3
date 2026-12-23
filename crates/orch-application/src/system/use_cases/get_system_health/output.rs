//! Outbound read model.

/// Workspace semantic version (application constant).
pub const WORKSPACE_VERSION: &str = "3.0.0-alpha.0";

/// Coarse health classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemHealthStatus {
    /// Healthy.
    Ok,
    /// Degraded.
    Degraded,
    /// Unhealthy.
    Unhealthy,
}

/// Health snapshot returned by the use case.
#[derive(Debug, Clone, PartialEq, Eq)]
/// Result payload.
pub struct GetSystemHealthOutput {
    /// Workspace version string.
    pub version: String,
    /// Status token.
    pub status: SystemHealthStatus,
    /// RFC3339 timestamp from the injected [`crate::shared::ports::Clock`].
    pub checked_at: String,
}
