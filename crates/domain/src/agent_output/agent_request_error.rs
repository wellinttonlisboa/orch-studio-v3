//! [`AgentRequestError`].

use thiserror::Error;

/// Why an answer was not taken.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum AgentRequestError {
    /// The agent does not wait for this anymore.
    #[error("agent.request_not_waiting")]
    NotWaiting,
    /// Someone answered before.
    #[error("agent.request_already_answered")]
    AlreadyAnswered,
    /// It does not answer what was asked.
    #[error("agent.request_answer_does_not_fit")]
    AnswerDoesNotFit,
}

impl AgentRequestError {
    /// Stable, translatable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::NotWaiting => "agent.request_not_waiting",
            Self::AlreadyAnswered => "agent.request_already_answered",
            Self::AnswerDoesNotFit => "agent.request_answer_does_not_fit",
        }
    }
}
