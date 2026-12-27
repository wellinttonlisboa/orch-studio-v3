//! [`SendAgentSessionMessageHandler`].

use crate::agent_run::ports::{AgentRunExecutor, AgentRunRegistry, NewAgentRun};
use crate::agent_session::AgentSessionStanding;
use crate::agent_session::ports::AgentSessionRepository;
use crate::mcp::use_cases::{ConnectMcpServersHandler, ConnectMcpServersQuery};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use domain::{
    AgentExecutionSettings, AgentRunOwner, AgentSessionId, AgentSessionMessage,
    AgentSessionMessageRole, AgentTask, PermissionCeiling, ProjectId, session_turn_prompt,
};

/// User message submitted to an agent session.
pub struct SendAgentSessionMessageQuery {
    /// Registered project id.
    pub project_id: String,
    /// Target session id.
    pub session_id: String,
    /// User prompt text.
    pub content: String,
    /// CLI from this message on; the one of the conversation when none is given.
    pub provider_slug: Option<String>,
    /// What the agent may do from this message on; the same as before when none is given.
    pub permission_ceiling: Option<String>,
}

/// The conversation with its agent working.
pub struct SendAgentSessionMessageOutput {
    /// Updated session, and the run that answers.
    pub standing: AgentSessionStanding,
}

/// Conversation text sent with each turn; some provider CLIs take it as one argument, and Linux
/// caps an argument at 128 KiB.
const MAX_CONVERSATION_CHARS: usize = 30_000;

/// Appends a message and starts the agent that answers it.
pub struct SendAgentSessionMessageHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
    executor: &'a dyn AgentRunExecutor,
    runs: &'a dyn AgentRunRegistry,
    clock: &'a dyn Clock,
    mcp: ConnectMcpServersHandler<'a>,
}

impl<'a> SendAgentSessionMessageHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
        executor: &'a dyn AgentRunExecutor,
        runs: &'a dyn AgentRunRegistry,
        clock: &'a dyn Clock,
        mcp: ConnectMcpServersHandler<'a>,
    ) -> Self {
        Self { projects, sessions, executor, runs, clock, mcp }
    }

    /// Returns as soon as the agent begins. Its answer comes to the conversation when it ends.
    pub async fn handle(
        &self,
        query: SendAgentSessionMessageQuery,
    ) -> Result<SendAgentSessionMessageOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let session_id = AgentSessionId::new(query.session_id).map_err(PortError::rejected)?;
        let mut session = self
            .sessions
            .get(&project_id, &session_id)
            .await?
            .ok_or_else(|| PortError::missing("session.not_found", ""))?;
        let owner = AgentRunOwner::Conversation(session_id.clone());
        if self.runs.active(&project_id, &owner).await?.is_some() {
            return Err(PortError::Refused { code: "session.busy", subject: String::new() });
        }
        session = AgentSessionStanding::among(session, &[]).session;
        if let Some(provider_slug) = query.provider_slug {
            session.work_with(provider_slug).map_err(PortError::rejected)?;
        }
        if let Some(ceiling) = query.permission_ceiling {
            session
                .allow(PermissionCeiling::from_str_token(&ceiling).map_err(PortError::rejected)?);
        }
        let mcp_servers = self
            .mcp
            .handle(ConnectMcpServersQuery {
                project_id: project_id.clone(),
                profile: None,
                allowed: Vec::new(),
            })
            .await?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
        let run_id = self.executor.next_id()?;
        let user_message =
            AgentSessionMessage::new(AgentSessionMessageRole::User, query.content.clone(), now)
                .map_err(PortError::rejected)?
                .of_run(Some(run_id.clone()));
        session.messages_mut().push(user_message);
        session.mark_running(now).map_err(PortError::rejected)?;
        self.sessions.save(&session).await?;

        // Conversations have no profile: the person picks what the agent may do.
        let task = AgentTask {
            provider_slug: session.provider_slug().to_owned(),
            prompt: session_turn_prompt(session.messages(), MAX_CONVERSATION_CHARS),
            settings: AgentExecutionSettings::without_profile(session.permission_ceiling()),
            mcp_servers,
        };
        let run = NewAgentRun {
            id: run_id,
            project_id: project_id.clone(),
            owner,
            stage: None,
            working_directory: session.working_folder(project.path()),
            task,
        };
        match self.executor.start(run).await {
            Ok(run) => Ok(SendAgentSessionMessageOutput {
                standing: AgentSessionStanding { session, run: Some(run) },
            }),
            Err(error) => {
                session.mark_failed(now);
                self.sessions.save(&session).await?;
                Err(error)
            }
        }
    }
}
