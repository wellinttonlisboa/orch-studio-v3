//! [`TaskGuidance`].

/// What a person wrote for one task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskGuidance {
    /// Id of the task.
    pub task: String,
    /// What to have in mind.
    pub text: String,
}
