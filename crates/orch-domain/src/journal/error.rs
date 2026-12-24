//! Journal bounded-context errors.

use thiserror::Error;

/// Validation failures for journal value objects.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum JournalError {
    /// Entry id failed validation.
    #[error("invalid journal entry id: {0}")]
    InvalidEntryId(String),
}
