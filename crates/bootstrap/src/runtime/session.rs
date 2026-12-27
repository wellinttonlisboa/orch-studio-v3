//! Conversations with agents and terminals.

use super::Runtime;
use super::foundation::Foundation;
use application::agent_session::ports::{
    AgentSessionRepository, QueuedMessages, SessionCheckpointRepository, SessionCopies,
    SessionGitSnapshot, SideChatRepository,
};
use application::agent_session::{ConversationLocks, ConversationTurns};
use application::terminal::ports::Terminals;
use infrastructure::agent_session::{
    CliSessionCopies, CliSessionGitSnapshot, SqliteAgentSessionRepository, SqliteQueuedMessages,
    SqliteSessionDurableRepository,
};
use infrastructure::terminal::PtyTerminals;
use std::sync::Arc;

/// Conversations with agents and terminals.
pub(super) struct SessionPorts {
    pub(super) agent_sessions: Arc<dyn AgentSessionRepository>,
    pub(super) queued_messages: Arc<dyn QueuedMessages>,
    pub(super) conversation_locks: ConversationLocks,
    pub(super) session_checkpoints: Arc<dyn SessionCheckpointRepository>,
    pub(super) side_chat: Arc<dyn SideChatRepository>,
    pub(super) session_git_snapshot: Arc<dyn SessionGitSnapshot>,
    pub(super) session_copies: Arc<dyn SessionCopies>,
    pub(super) terminals: Arc<dyn Terminals>,
}

impl SessionPorts {
    pub(super) fn wire(base: &Foundation) -> Self {
        let agent_sessions: Arc<dyn AgentSessionRepository> =
            Arc::new(SqliteAgentSessionRepository::new(base.database.clone()));
        let session_durable: Arc<SqliteSessionDurableRepository> =
            Arc::new(SqliteSessionDurableRepository::new(base.database.clone()));
        let session_checkpoints: Arc<dyn SessionCheckpointRepository> = session_durable.clone();
        let side_chat: Arc<dyn SideChatRepository> = session_durable;
        let session_git_snapshot: Arc<dyn SessionGitSnapshot> = Arc::new(CliSessionGitSnapshot);
        Self {
            agent_sessions,
            queued_messages: Arc::new(SqliteQueuedMessages::new(base.database.clone())),
            conversation_locks: ConversationLocks::default(),
            session_checkpoints,
            side_chat,
            session_git_snapshot,
            session_copies: Arc::new(CliSessionCopies),
            terminals: Arc::new(PtyTerminals::new()),
        }
    }
}

impl Runtime {
    /// What begins the turns of the conversations.
    #[must_use]
    pub fn conversation_turns(&self) -> ConversationTurns<'_> {
        ConversationTurns {
            projects: self.projects(),
            sessions: self.agent_sessions(),
            queue: self.queued_messages(),
            locks: &self.session.conversation_locks,
            executor: self.agent_run_executor(),
            runs: self.agent_run_registry(),
            clock: self.clock(),
            mcp: self.connect_mcp_servers(),
        }
    }

    /// Terminals of this computer.
    #[must_use]
    pub fn terminals(&self) -> &dyn Terminals {
        self.session.terminals.as_ref()
    }

    /// Free-form agent session persistence.
    #[must_use]
    pub fn agent_sessions(&self) -> &dyn AgentSessionRepository {
        self.session.agent_sessions.as_ref()
    }

    /// Messages that wait for the agents of the conversations.
    #[must_use]
    pub fn queued_messages(&self) -> &dyn QueuedMessages {
        self.session.queued_messages.as_ref()
    }

    /// Session checkpoint persistence.
    #[must_use]
    pub fn session_checkpoints(&self) -> &dyn SessionCheckpointRepository {
        self.session.session_checkpoints.as_ref()
    }

    /// Side chat message store.
    #[must_use]
    pub fn side_chat(&self) -> &dyn SideChatRepository {
        self.session.side_chat.as_ref()
    }

    /// Copies of a project for conversations to work in.
    #[must_use]
    pub fn session_copies(&self) -> &dyn SessionCopies {
        self.session.session_copies.as_ref()
    }

    /// Git snapshot adapter for session rewind.
    #[must_use]
    pub fn session_git_snapshot(&self) -> &dyn SessionGitSnapshot {
        self.session.session_git_snapshot.as_ref()
    }
}
