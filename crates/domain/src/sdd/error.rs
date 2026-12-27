//! Spec-driven development domain errors.

use thiserror::Error;

/// Validation or parse errors in the SDD bounded context.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum SddError {
    /// Relative path is not allowed inside the card spec workspace.
    #[error("file.unsafe_path: {0}")]
    InvalidArtifactPath(String),
    /// Markdown task list could not be parsed at the requested location.
    #[error("spec.tasks_changed")]
    TasksToggle(String),
    /// Task checklist parse error.
    #[error("spec.unreadable_tasks")]
    TasksParse(String),
    /// Analyze gate could not run on supplied content.
    #[error("spec.not_analyzed")]
    Analyze(String),
}
