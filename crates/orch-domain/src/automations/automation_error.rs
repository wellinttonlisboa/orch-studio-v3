//! Automation domain errors.

/// Validation failures for automations aggregates.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AutomationError {
    /// Invalid identifier token.
    #[error("request.invalid_id: {0}")]
    InvalidId(String),
    /// Invalid field or aggregate state.
    #[error("automation.invalid_{0}")]
    InvalidField(String),
    /// Unknown enum token.
    #[error("request.invalid_value: {0}")]
    InvalidToken(String),
    /// Cron or interval expression rejected.
    #[error("automation.invalid_schedule")]
    InvalidSchedule(String),
}
