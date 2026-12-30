//! [`ConversationTurns`].

use domain::{
    AgentExecutionSettings, AgentMemory, AgentRunOwner, AgentSession, AgentSessionId,
    AgentSessionMessage, AgentSessionMessageRole, AgentTask, MessageAttachment, ModelId,
    PermissionCeiling, Project, ProjectId, ReasoningEffort, RecalledPiece, recalled_text,
};

use tokio::sync::OwnedMutexGuard;

use crate::agent_run::ports::{AgentRunExecutor, AgentRunRegistry, NewAgentRun};
use crate::agent_session::attachment_reader::{AttachmentReader, Material, Reading};
use crate::agent_session::ports::{AgentSessionRepository, QueuedMessages};
use crate::agent_session::{AgentSessionStanding, ConversationLocks};
use crate::knowledge::services::Recall;
use crate::mcp::use_cases::{ConnectMcpServersHandler, ConnectMcpServersQuery};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError, domain_unix_ms};

/// Begins the turns of a conversation, whatever the agent is asked for.
pub struct ConversationTurns<'a> {
    /// Where they work.
    pub projects: &'a dyn ProjectRepository,
    /// The conversations.
    pub sessions: &'a dyn AgentSessionRepository,
    /// Messages that wait.
    pub queue: &'a dyn QueuedMessages,
    /// Reads what comes with the messages.
    pub attachments: AttachmentReader<'a>,
    /// Keeps two turns from beginning together.
    pub locks: &'a ConversationLocks,
    /// Starts the agents.
    pub executor: &'a dyn AgentRunExecutor,
    /// Agents that work now.
    pub runs: &'a dyn AgentRunRegistry,
    /// The moment of now.
    pub clock: &'a dyn Clock,
    /// MCP servers that the agents may call.
    pub mcp: ConnectMcpServersHandler<'a>,
    /// Reminds the agents of what is known about the project.
    pub recall: Recall<'a>,
}

/// A conversation where no agent works, and none begins until this goes away.
pub(super) struct QuietConversation {
    pub(super) project: Project,
    pub(super) session: AgentSession,
    _turn: OwnedMutexGuard<()>,
}

/// What to do with an agent that is still working.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum WhileWorking {
    Refuse,
    Stop,
}

/// What comes into a conversation with a turn.
pub(super) struct TurnMessage {
    pub(super) role: AgentSessionMessageRole,
    pub(super) content: String,
    /// What the conversation already keeps.
    pub(super) attachments: Vec<MessageAttachment>,
    /// What the agent may do in this turn, when it is not what the person picked.
    pub(super) ceiling: Option<PermissionCeiling>,
    /// The one of the queue that it was. It leaves the queue when it is in the conversation.
    pub(super) queued_id: Option<String>,
}

impl ConversationTurns<'_> {
    /// Finds a conversation, and keeps others from beginning a turn in it.
    pub(super) async fn quiet(
        &self,
        project_id: String,
        session_id: String,
        working: WhileWorking,
    ) -> Result<QuietConversation, PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let project = self.projects.find_by_id(&project_id).await?;
        let project = project.ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let session_id = AgentSessionId::new(session_id).map_err(PortError::rejected)?;
        let turn = self.locks.hold(&session_id).await;
        let owner = AgentRunOwner::Conversation(session_id.clone());
        let working_run = self.runs.active(&project_id, &owner).await?;
        if let Some(run) = working_run {
            if working == WhileWorking::Refuse {
                return Err(PortError::Refused { code: "session.busy", subject: String::new() });
            }
            self.executor.stop(run.id()).await?;
        }
        // Read only now: what ended in the meantime is in it.
        let session = self.sessions.get(&project_id, &session_id).await?;
        let session = session.ok_or_else(|| PortError::missing("session.not_found", ""))?;
        let session = AgentSessionStanding::among(session, &[]).session;
        Ok(QuietConversation { project, session, _turn: turn })
    }

    /// Puts a message in the conversation and starts the agent. `ask` gives its prompt and what its
    /// CLI knows, with the message already there.
    pub(super) async fn begin(
        &self,
        conversation: QuietConversation,
        message: TurnMessage,
        ask: impl FnOnce(&AgentSession) -> (String, AgentMemory) + Send,
    ) -> Result<(), PortError> {
        let QuietConversation { project, mut session, _turn } = conversation;
        let project_id = session.project_id().clone();
        let folder = session.working_folder(project.path());
        // Before anything is written: what cannot be read stops the message.
        let reading = Reading {
            project_id: &project_id,
            session_id: session.id(),
            folder: &folder,
            project: project.path(),
            provider_slug: session.provider_slug(),
        };
        let material = self.attachments.read(&reading, &message.attachments).await?;
        let servers = ConnectMcpServersQuery {
            project_id: project_id.clone(),
            profile: None,
            allowed: Vec::new(),
            owner: AgentRunOwner::Conversation(session.id().clone()),
        };
        let mcp_servers = self.mcp.handle(servers).await?;
        let ceiling = message.ceiling.unwrap_or(session.permission_ceiling());
        let recalled = self.remember(&project, &session, &message).await;
        let now = domain_unix_ms(self.clock)?;
        let run_id = self.executor.next_id()?;
        let said = AgentSessionMessage::new(message.role, message.content, now)
            .map_err(PortError::rejected)?;
        let said = said.with(message.attachments).recalling(recalled.clone());
        session.messages_mut().push(said.of_run(Some(run_id.clone())));
        session.mark_running(now).map_err(PortError::rejected)?;
        self.sessions.save(&session).await?;
        if let Some(id) = message.queued_id {
            self.queue.remove(session.id(), &id).await?;
        }

        let (prompt, memory) = ask(&session);
        let Material { text, images } = material;
        let text = recalled_text(&recalled) + &text;
        let (prompt, memory) = (format!("{text}{prompt}"), memory.with_news(&text));
        // Conversations have no profile: the person picks what the agent may do, and the model.
        let model = session.model_id().and_then(|own| ModelId::new(own).ok());
        let effort =
            session.reasoning_effort().and_then(|own| ReasoningEffort::from_str_token(own).ok());
        let task = AgentTask {
            provider_slug: session.provider_slug().to_owned(),
            prompt,
            settings: AgentExecutionSettings::for_choice(ceiling, model, effort),
            mcp_servers,
            images,
            memory,
            additional_roots: Vec::new(),
        };
        let run = NewAgentRun {
            id: run_id,
            project_id,
            owner: AgentRunOwner::Conversation(session.id().clone()),
            stage: None,
            working_directory: folder,
            task,
        };
        if let Err(error) = self.executor.start(run).await {
            session.mark_failed(now);
            self.sessions.save(&session).await?;
            return Err(error);
        }
        let owner = AgentRunOwner::Conversation(session.id().clone());
        self.recall.used(session.project_id(), &owner, &recalled).await;
        Ok(())
    }

    /// What is known about the project that has to do with a message of the person. Its agent
    /// still has what came with the messages that its CLI kept.
    async fn remember(
        &self,
        project: &Project,
        session: &AgentSession,
        message: &TurnMessage,
    ) -> Vec<RecalledPiece> {
        // A command of the CLI has to be the first thing that it reads.
        if message.role != AgentSessionMessageRole::User || message.content.starts_with('/') {
            return Vec::new();
        }
        let kept = session.cli_session().map_or(0, |own| own.known_messages);
        let kept = session.messages().iter().take(kept);
        let known: Vec<_> = kept.flat_map(|own| own.recalled().iter().cloned()).collect();
        self.recall.about(project, &message.content, &known).await
    }
}
