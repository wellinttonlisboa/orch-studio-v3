//! Settings validation failures.

/// Errors raised by settings value objects and aggregates.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SettingsError {
    /// Invalid theme token.
    #[error("invalid theme preference: {0}")]
    InvalidTheme(String),
    /// Invalid language token.
    #[error("invalid language preference: {0}")]
    InvalidLanguage(String),
    /// Invalid developer profile field.
    #[error("invalid developer profile field: {0}")]
    InvalidProfileField(String),
    /// Invalid attention or shortcut preference field.
    #[error("invalid preference: {0}")]
    InvalidPreference(String),
}
