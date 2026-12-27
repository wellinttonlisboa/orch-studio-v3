//! [`ProjectActionError`].

use thiserror::Error;

/// Why an action cannot be as it was asked.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ProjectActionError {
    /// Its id is empty or too long.
    #[error("request.invalid_id: {0}")]
    InvalidId(String),
    /// It has no name, or one that is too long.
    #[error("action.invalid_name")]
    InvalidName,
    /// It has no command, or one with characters that a screen does not show.
    #[error("action.invalid_command")]
    InvalidCommand,
    /// Its shortcut is not a digit from 1 to 9.
    #[error("action.invalid_shortcut")]
    InvalidShortcut,
    /// A word that is not one of the known ones.
    #[error("request.invalid_value: {0}")]
    Unknown(String),
}
