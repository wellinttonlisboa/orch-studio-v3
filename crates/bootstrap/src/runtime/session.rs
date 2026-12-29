//! Conversations with agents and terminals.

use super::Runtime;
use super::foundation::Foundation;
use application::agent_session::ports::{
    AgentSessionRepository, AttachmentStore, MergeWorks, QueuedMessages,
    SessionCheckpointRepository, SessionCopies, SessionGitSnapshot, SideChatRepository,
};
use application::agent_session::{AttachmentReader, ConversationLocks, ConversationTurns};
use application::issue::use_cases::ReadIssueHandler;
use application::terminal::ports::Terminals;
use infrastructure::agent_session::{
    CliSessionCopies, CliSessionGitSnapshot, FsAttachmentStore, GitMergeWorks,
    SqliteAgentSessionRepository, SqliteQueuedMessages, SqliteSessionDurableRepository,
};
use infrastructure::terminal::PtyTerminals;
use std::sync::Arc;

/// Conversations with agents and terminals.
pub(super) struct SessionPorts {
    pub(super) agent_sessions: Arc<dyn AgentSessionRepository>,
    pub(super) queued_messages: Arc<dyn QueuedMessages>,
    pub(super) attachments: Arc<dyn AttachmentStore>,
    pub(super) conversation_locks: ConversationLocks,
    pub(super) session_checkpoints: Arc<dyn SessionCheckpointRepository>,
    pub(super) side_chat: Arc<dyn SideChatRepository>,
    pub(super) session_git_snapshot: Arc<dyn SessionGitSnapshot>,
    pub(super) session_copies: Arc<dyn SessionCopies>,
    pub(super) merge_works: Arc<dyn MergeWorks>,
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
            attachments: Arc::new(FsAttachmentStore::new(&base.config_dir)),
            conversation_locks: ConversationLocks::default(),
            session_checkpoints,
            side_chat,
            session_git_snapshot,
            session_copies: Arc::new(CliSessionCopies),
            merge_works: Arc::new(GitMergeWorks::default()),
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
            attachments: AttachmentReader {
                store: self.attachments(),
                files: self.project_file_reader(),
                boards: self.boards(),
                issues: ReadIssueHandler::new(
                    self.tracker_keys(),
                    self.issue_tracker(),
                    self.boards(),
                    self.card_issues(),
                ),
                skills: self.skill_reader(),
                agents: self.agents(),
            },
            locks: &self.session.conversation_locks,
            executor: self.agent_run_executor(),
            runs: self.agent_run_registry(),
            clock: self.clock(),
            mcp: self.connect_mcp_servers(),
            recall: self.recall(),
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

    /// Files that came with the messages.
    #[must_use]
    pub fn attachments(&self) -> &dyn AttachmentStore {
        self.session.attachments.as_ref()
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

    /// What was decided about the conflicts of the copies.
    #[must_use]
    pub fn merge_works(&self) -> &dyn MergeWorks {
        self.session.merge_works.as_ref()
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
