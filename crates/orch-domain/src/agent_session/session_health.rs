//! [`SessionHealth`] — watchdog-derived session state.

/// High-level session health for UI indicators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionHealth {
    /// Recent agent activity.
    Healthy,
    /// Quiet period exceeded but not yet stalled.
    Quiet,
    /// Stalled: no activity beyond policy threshold.
    Stalled,
    /// Stop requested / in grace period.
    Stopping,
}

impl SessionHealth {
    /// Wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Healthy => "healthy",
            Self::Quiet => "quiet",
            Self::Stalled => "stalled",
            Self::Stopping => "stopping",
        }
    }
}
