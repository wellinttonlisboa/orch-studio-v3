//! Initiative validation and lifecycle failures.

/// Errors raised by the initiative aggregate.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InitiativeError {
    /// Initiative id is not `INIT-` plus a positive number.
    #[error("initiative.invalid_id: {0}")]
    InvalidId(String),
    /// Title is empty.
    #[error("initiative.invalid_title")]
    InvalidTitle,
    /// Status token is unknown.
    #[error("initiative.invalid_status: {0}")]
    InvalidStatus(String),
    /// The requested change is not allowed from the current status.
    #[error("initiative.illegal_transition: {0}")]
    IllegalTransition(String),
    /// Contract checks did not all pass.
    #[error("initiative.checks_failed")]
    ChecksFailed,
    /// The execution plan has a cycle.
    #[error("initiative.cycle: {0}")]
    Cycle(String),
    /// The plan is empty or names a project that is not a member.
    #[error("initiative.invalid_plan: {0}")]
    InvalidPlan(String),
    /// A contract artifact is missing a required field.
    #[error("initiative.invalid_contract: {0}")]
    InvalidContract(String),
    /// Feedback is required to request changes.
    #[error("initiative.feedback_required")]
    FeedbackRequired,
}
