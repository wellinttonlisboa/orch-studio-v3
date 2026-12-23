//! Sprint bounded-context errors.

use thiserror::Error;

/// Sprint invariant or validation failure.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SprintError {
    /// Sprint id failed validation.
    #[error("invalid sprint id: {0}")]
    InvalidSprintId(String),
    /// Sprint name failed validation.
    #[error("invalid sprint name: {0}")]
    InvalidSprintName(String),
    /// Invalid status transition.
    #[error("invalid sprint status transition from {from} to {to}")]
    InvalidSprintStatusTransition { from: &'static str, to: &'static str },
    /// Linked card token malformed.
    #[error("invalid sprint card link: {0}")]
    InvalidCardLink(String),
    /// Duplicate card link on sprint.
    #[error("card link already on sprint")]
    DuplicateCardLink,
    /// Card link missing on sprint.
    #[error("card link not on sprint")]
    CardLinkNotFound,
    /// Linked project already present.
    #[error("project already linked to sprint")]
    DuplicateProjectLink,
    /// Linked project missing.
    #[error("project not linked to sprint")]
    ProjectLinkNotFound,
    /// End date before start.
    #[error("sprint end date must be on or after start date")]
    InvalidDateRange,
}
