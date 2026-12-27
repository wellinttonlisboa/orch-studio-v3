//! System bounded-context errors.

use thiserror::Error;

/// Rule violations of the system context.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SystemError {
    /// It cannot be the name of a command.
    #[error("command.invalid_name: {0}")]
    InvalidCommandName(String),
}
