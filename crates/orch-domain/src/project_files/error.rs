//! Project file browser validation errors.

use thiserror::Error;

/// Project file browser domain errors.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ProjectFileError {
    /// Relative path token rejected by domain rules.
    #[error("invalid relative path: {0}")]
    InvalidRelativePath(String),
}
