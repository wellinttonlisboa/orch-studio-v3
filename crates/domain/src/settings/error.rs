//! Settings validation failures.

/// Errors raised by settings value objects and aggregates.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SettingsError {
    /// Invalid theme token.
    #[error("request.invalid_value: {0}")]
    InvalidTheme(String),
    /// Invalid language token.
    #[error("request.invalid_value: {0}")]
    InvalidLanguage(String),
    /// Invalid developer profile field.
    #[error("settings.invalid_{0}")]
    InvalidProfileField(String),
    /// Invalid attention or shortcut preference field.
    #[error("settings.invalid_{0}")]
    InvalidPreference(String),
}
