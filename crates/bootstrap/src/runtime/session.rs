//! Conversations with agents and terminals.

use super::Runtime;
use super::foundation::Foundation;
use super::project::ProjectPorts;
use application::agent_session::ports::{
    AgentSessionRepository, SessionCheckpointRepository, SessionCopies, SessionGitSnapshot,
    SideChatRepository,
};
use application::terminal::ports::{
    PtyRunner, ShellWorkingDirectoryResolver, TerminalSessionStore,
};
use infrastructure::agent_session::{
    CliSessionCopies, CliSessionGitSnapshot, SqliteAgentSessionRepository,
    SqliteSessionDurableRepository,
};
use infrastructure::terminal::{
    FsShellWorkingDirectoryResolver, InMemoryTerminalSessionStore, PortablePtyRunner,
};
use std::sync::Arc;

/// Conversations with agents and terminals.
pub(super) struct SessionPorts {
    pub(super) agent_sessions: Arc<dyn AgentSessionRepository>,
    pub(super) session_checkpoints: Arc<dyn SessionCheckpointRepository>,
    pub(super) side_chat: Arc<dyn SideChatRepository>,
    pub(super) session_git_snapshot: Arc<dyn SessionGitSnapshot>,
    pub(super) session_copies: Arc<dyn SessionCopies>,
    pub(super) pty: Arc<dyn PtyRunner>,
    pub(super) terminal_sessions: Arc<dyn TerminalSessionStore>,
    pub(super) cwd_resolver: Arc<dyn ShellWorkingDirectoryResolver>,
}

impl SessionPorts {
    pub(super) fn wire(base: &Foundation, project: &ProjectPorts) -> Self {
        let cwd_resolver: Arc<dyn ShellWorkingDirectoryResolver> =
            Arc::new(FsShellWorkingDirectoryResolver::new(Arc::clone(&project.projects)));
        let agent_sessions: Arc<dyn AgentSessionRepository> =
            Arc::new(SqliteAgentSessionRepository::new(base.database.clone()));
        let session_durable: Arc<SqliteSessionDurableRepository> =
            Arc::new(SqliteSessionDurableRepository::new(base.database.clone()));
        let session_checkpoints: Arc<dyn SessionCheckpointRepository> = session_durable.clone();
        let side_chat: Arc<dyn SideChatRepository> = session_durable;
        let session_git_snapshot: Arc<dyn SessionGitSnapshot> = Arc::new(CliSessionGitSnapshot);
        let pty: Arc<dyn PtyRunner> = Arc::new(PortablePtyRunner::new()) as Arc<dyn PtyRunner>;
        let terminal_sessions: Arc<dyn TerminalSessionStore> =
            Arc::new(InMemoryTerminalSessionStore::new()) as Arc<dyn TerminalSessionStore>;
        Self {
            agent_sessions,
            session_checkpoints,
            side_chat,
            session_git_snapshot,
            session_copies: Arc::new(CliSessionCopies),
            pty,
            terminal_sessions,
            cwd_resolver,
        }
    }
}

impl Runtime {
    /// PTY runner port.
    #[must_use]
    pub fn pty(&self) -> &dyn PtyRunner {
        self.session.pty.as_ref()
    }

    /// Shared PTY runner handle for background streaming tasks.
    #[must_use]
    pub fn pty_arc(&self) -> Arc<dyn PtyRunner> {
        Arc::clone(&self.session.pty)
    }

    /// Terminal session metadata store.
    #[must_use]
    pub fn terminal_sessions(&self) -> &dyn TerminalSessionStore {
        self.session.terminal_sessions.as_ref()
    }

    /// Terminal working-directory resolver.
    #[must_use]
    pub fn cwd_resolver(&self) -> &dyn ShellWorkingDirectoryResolver {
        self.session.cwd_resolver.as_ref()
    }

    /// Free-form agent session persistence.
    #[must_use]
    pub fn agent_sessions(&self) -> &dyn AgentSessionRepository {
        self.session.agent_sessions.as_ref()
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
