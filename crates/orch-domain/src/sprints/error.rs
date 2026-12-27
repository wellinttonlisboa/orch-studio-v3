//! Sprint bounded-context errors.

use thiserror::Error;

/// Sprint invariant or validation failure.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SprintError {
    /// Sprint id failed validation.
    #[error("request.invalid_id: {0}")]
    InvalidSprintId(String),
    /// Sprint name failed validation.
    #[error("request.invalid_name")]
    InvalidSprintName(String),
    /// Invalid status transition.
    #[error("sprint.status_not_reachable")]
    InvalidSprintStatusTransition { from: &'static str, to: &'static str },
    /// Linked card token malformed.
    #[error("request.invalid_id: {0}")]
    InvalidCardLink(String),
    /// Duplicate card link on sprint.
    #[error("sprint.card_already_linked")]
    DuplicateCardLink,
    /// Card link missing on sprint.
    #[error("sprint.card_not_linked")]
    CardLinkNotFound,
    /// Linked project already present.
    #[error("sprint.project_already_linked")]
    DuplicateProjectLink,
    /// Linked project missing.
    #[error("sprint.project_not_linked")]
    ProjectLinkNotFound,
    /// End date before start.
    #[error("sprint.ends_before_start")]
    InvalidDateRange,
}
