//! [`ConversationTurns`].

use domain::{
    AgentExecutionSettings, AgentMemory, AgentRunOwner, AgentSession, AgentSessionId,
    AgentSessionMessage, AgentSessionMessageRole, AgentTask, Project, ProjectId,
};

use crate::agent_run::ports::{AgentRunExecutor, AgentRunRegistry, NewAgentRun};
use crate::agent_session::AgentSessionStanding;
use crate::agent_session::ports::AgentSessionRepository;
use crate::mcp::use_cases::{ConnectMcpServersHandler, ConnectMcpServersQuery};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError, domain_unix_ms};

/// Begins the turns of a conversation, whatever the agent is asked for.
pub struct ConversationTurns<'a> {
    /// Where they work.
    pub projects: &'a dyn ProjectRepository,
    /// The conversations.
    pub sessions: &'a dyn AgentSessionRepository,
    /// Starts the agents.
    pub executor: &'a dyn AgentRunExecutor,
    /// Agents that work now.
    pub runs: &'a dyn AgentRunRegistry,
    /// The moment of now.
    pub clock: &'a dyn Clock,
    /// MCP servers that the agents may call.
    pub mcp: ConnectMcpServersHandler<'a>,
}

/// A conversation where no agent works.
pub(super) struct QuietConversation {
    pub(super) project: Project,
    pub(super) session: AgentSession,
}

impl ConversationTurns<'_> {
    /// Finds a conversation. It is refused while its agent works.
    pub(super) async fn quiet(
        &self,
        project_id: String,
        session_id: String,
    ) -> Result<QuietConversation, PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let project = self.projects.find_by_id(&project_id).await?;
        let project = project.ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let session_id = AgentSessionId::new(session_id).map_err(PortError::rejected)?;
        let session = self.sessions.get(&project_id, &session_id).await?;
        let session = session.ok_or_else(|| PortError::missing("session.not_found", ""))?;
        let owner = AgentRunOwner::Conversation(session_id);
        if self.runs.active(&project_id, &owner).await?.is_some() {
            return Err(PortError::Refused { code: "session.busy", subject: String::new() });
        }
        let session = AgentSessionStanding::among(session, &[]).session;
        Ok(QuietConversation { project, session })
    }

    /// Puts a message in the conversation and starts the agent. `ask` gives its prompt and what its
    /// CLI knows, with the message already there.
    pub(super) async fn begin(
        &self,
        conversation: QuietConversation,
        role: AgentSessionMessageRole,
        content: String,
        ask: impl FnOnce(&AgentSession) -> (String, AgentMemory) + Send,
    ) -> Result<AgentSessionStanding, PortError> {
        let QuietConversation { project, mut session } = conversation;
        let project_id = session.project_id().clone();
        let servers = ConnectMcpServersQuery {
            project_id: project_id.clone(),
            profile: None,
            allowed: Vec::new(),
        };
        let mcp_servers = self.mcp.handle(servers).await?;
        let now = domain_unix_ms(self.clock)?;
        let run_id = self.executor.next_id()?;
        let message = AgentSessionMessage::new(role, content, now).map_err(PortError::rejected)?;
        session.messages_mut().push(message.of_run(Some(run_id.clone())));
        session.mark_running(now).map_err(PortError::rejected)?;
        self.sessions.save(&session).await?;

        let (prompt, memory) = ask(&session);
        // Conversations have no profile: the person picks what the agent may do.
        let task = AgentTask {
            provider_slug: session.provider_slug().to_owned(),
            prompt,
            settings: AgentExecutionSettings::without_profile(session.permission_ceiling()),
            mcp_servers,
            memory,
        };
        let run = NewAgentRun {
            id: run_id,
            project_id,
            owner: AgentRunOwner::Conversation(session.id().clone()),
            stage: None,
            working_directory: session.working_folder(project.path()),
            task,
        };
        match self.executor.start(run).await {
            Ok(run) => Ok(AgentSessionStanding { session, run: Some(run) }),
            Err(error) => {
                session.mark_failed(now);
                self.sessions.save(&session).await?;
                Err(error)
            }
        }
    }
}
