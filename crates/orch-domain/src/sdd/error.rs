//! Spec-driven development domain errors.

use thiserror::Error;

/// Validation or parse errors in the SDD bounded context.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum SddError {
    /// Relative path is not allowed inside the card spec workspace.
    #[error("invalid spec artifact path: {0}")]
    InvalidArtifactPath(String),
    /// Markdown task list could not be parsed at the requested location.
    #[error("tasks.md toggle failed: {0}")]
    TasksToggle(String),
    /// Task checklist parse error.
    #[error("tasks.md parse error: {0}")]
    TasksParse(String),
    /// Analyze gate could not run on supplied content.
    #[error("spec analyze error: {0}")]
    Analyze(String),
}
