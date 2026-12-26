//! Automation domain errors.

/// Validation failures for automations aggregates.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AutomationError {
    /// Invalid identifier token.
    #[error("invalid automation id: {0}")]
    InvalidId(String),
    /// Invalid field or aggregate state.
    #[error("invalid automation field: {0}")]
    InvalidField(String),
    /// Unknown enum token.
    #[error("invalid automation token: {0}")]
    InvalidToken(String),
    /// Cron or interval expression rejected.
    #[error("invalid schedule: {0}")]
    InvalidSchedule(String),
}
