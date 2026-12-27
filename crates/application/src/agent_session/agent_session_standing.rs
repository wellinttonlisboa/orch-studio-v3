//! [`AgentSessionStanding`].

use domain::{
    AgentRunOwner, AgentRunSnapshot, AgentRunStatus, AgentSession, AgentSessionStatus,
    QueuedMessage,
};

/// A conversation and what is happening in it now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSessionStanding {
    /// The conversation.
    pub session: AgentSession,
    /// The agent that is answering.
    pub run: Option<AgentRunSnapshot>,
    /// Messages that wait for it, the next first.
    pub queue: Vec<QueuedMessage>,
}

impl AgentSessionStanding {
    /// Puts a conversation together with the runs of its project. One whose agent is gone, because
    /// the app closed in the middle, is not working anymore.
    #[must_use]
    pub fn among(mut session: AgentSession, runs: &[AgentRunSnapshot]) -> Self {
        let owner = AgentRunOwner::Conversation(session.id().clone());
        let mut live = runs.iter().filter(|run| run.status() == AgentRunStatus::Running);
        let run = live.find(|run| *run.owner() == owner).cloned();
        if run.is_none() && session.status() == AgentSessionStatus::Running {
            session.mark_stopped(session.updated_at_unix_ms());
        }
        Self { session, run, queue: Vec::new() }
    }

    /// Brings the messages that wait in it.
    #[must_use]
    pub fn with_queue(self, queue: Vec<QueuedMessage>) -> Self {
        Self { queue, ..self }
    }
}
