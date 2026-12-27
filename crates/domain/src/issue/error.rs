//! Issue bounded-context errors.

use thiserror::Error;

/// What cannot be an address or a search of a tracker.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum IssueError {
    /// Address that the app cannot use.
    #[error("issue.invalid_address: {0}")]
    InvalidAddress(String),
}
