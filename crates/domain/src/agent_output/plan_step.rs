//! [`PlanStep`].

/// One step of the agent's own to-do list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanStep {
    /// Text of the agent.
    pub text: String,
    /// Where it stands.
    pub state: PlanStepState,
}

/// Life of a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanStepState {
    /// Not started.
    Pending,
    /// The agent is on it.
    InProgress,
    /// Done.
    Completed,
}

impl PlanStepState {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
        }
    }
}
