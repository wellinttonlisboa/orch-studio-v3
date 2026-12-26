//! Conversations with agents and terminals.

use super::OrchRuntime;
use super::agents::AgentPorts;
use super::foundation::Foundation;
use super::project::ProjectPorts;
use orch_application::agent_session::ports::{
    AgentSessionRepository, AgentSessionTurnRunner, SessionBehaviorRepository,
    SessionCheckpointRepository, SessionGitSnapshot, SideChatRepository,
};
use orch_application::terminal::ports::{
    PtyRunner, ShellWorkingDirectoryResolver, TerminalSessionStore,
};
use orch_infrastructure::agent_session::{
    CliAgentSessionTurnRunner, CliSessionGitSnapshot, SqliteAgentSessionRepository,
    SqliteSessionDurableRepository,
};
use orch_infrastructure::terminal::{
    FsShellWorkingDirectoryResolver, InMemoryTerminalSessionStore, PortablePtyRunner,
};
use std::sync::Arc;

/// Conversations with agents and terminals.
pub(super) struct SessionPorts {
    pub(super) agent_sessions: Arc<dyn AgentSessionRepository>,
    pub(super) agent_session_turn_runner: Arc<dyn AgentSessionTurnRunner>,
    pub(super) session_checkpoints: Arc<dyn SessionCheckpointRepository>,
    pub(super) side_chat: Arc<dyn SideChatRepository>,
    pub(super) session_behavior: Arc<dyn SessionBehaviorRepository>,
    pub(super) session_git_snapshot: Arc<dyn SessionGitSnapshot>,
    pub(super) pty: Arc<dyn PtyRunner>,
    pub(super) terminal_sessions: Arc<dyn TerminalSessionStore>,
    pub(super) cwd_resolver: Arc<dyn ShellWorkingDirectoryResolver>,
}

impl SessionPorts {
    pub(super) fn wire(base: &Foundation, agents: &AgentPorts, project: &ProjectPorts) -> Self {
        let cwd_resolver: Arc<dyn ShellWorkingDirectoryResolver> =
            Arc::new(FsShellWorkingDirectoryResolver::new(Arc::clone(&project.projects)));
        let agent_sessions: Arc<dyn AgentSessionRepository> =
            Arc::new(SqliteAgentSessionRepository::new(base.database.clone()));
        let agent_session_turn_runner: Arc<dyn AgentSessionTurnRunner> =
            Arc::new(CliAgentSessionTurnRunner::new(
                Arc::clone(&agents.agents),
                base.config_dir.join("runs"),
            ));
        let session_durable: Arc<SqliteSessionDurableRepository> =
            Arc::new(SqliteSessionDurableRepository::new(base.database.clone()));
        let session_checkpoints: Arc<dyn SessionCheckpointRepository> = session_durable.clone();
        let side_chat: Arc<dyn SideChatRepository> = session_durable.clone();
        let session_behavior: Arc<dyn SessionBehaviorRepository> = session_durable;
        let session_git_snapshot: Arc<dyn SessionGitSnapshot> =
            Arc::new(CliSessionGitSnapshot::new(Arc::clone(&project.projects)));
        let pty: Arc<dyn PtyRunner> = Arc::new(PortablePtyRunner::new()) as Arc<dyn PtyRunner>;
        let terminal_sessions: Arc<dyn TerminalSessionStore> =
            Arc::new(InMemoryTerminalSessionStore::new()) as Arc<dyn TerminalSessionStore>;
        Self {
            agent_sessions,
            agent_session_turn_runner,
            session_checkpoints,
            side_chat,
            session_behavior,
            session_git_snapshot,
            pty,
            terminal_sessions,
            cwd_resolver,
        }
    }
}

impl OrchRuntime {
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

    /// Free-form agent session CLI runner.
    #[must_use]
    pub fn agent_session_turn_runner(&self) -> &dyn AgentSessionTurnRunner {
        self.session.agent_session_turn_runner.as_ref()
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

    /// Per-session watchdog behavior store.
    #[must_use]
    pub fn session_behavior(&self) -> &dyn SessionBehaviorRepository {
        self.session.session_behavior.as_ref()
    }

    /// Git snapshot adapter for session rewind.
    #[must_use]
    pub fn session_git_snapshot(&self) -> &dyn SessionGitSnapshot {
        self.session.session_git_snapshot.as_ref()
    }
}
