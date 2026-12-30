//! [`ContinueElsewhereHandler`].

use domain::{
    AgentSession, AgentSessionCreateParams, AgentSessionId, AgentSessionMessageRole,
    PermissionCeiling,
};

use super::send_agent_session_message::MAX_CONVERSATION_CHARS;
use crate::agent_session::ConversationTurns;
use crate::agent_session::conversation_turns::{TurnMessage, WhileWorking};
use crate::agent_session::ports::SessionCheckpointRepository;
use crate::shared::ports::{PortError, domain_unix_ms};
use crate::shared::unique_entity_id::unique_entity_id;

/// The conversation that ends here, and how the other one begins.
pub struct ContinueElsewhereQuery {
    /// Registered project id.
    pub project_id: String,
    /// The conversation that has the work until now.
    pub session_id: String,
    /// Title of the new one.
    pub title: String,
    /// Its first message, with the summary.
    pub content: String,
    /// CLI of the new one.
    pub provider_slug: String,
    /// What its agent may do.
    pub permission_ceiling: String,
}

/// Goes on with the work of a conversation in a new one, which only knows what the first message
/// says. The separate copy of the project goes along, because the work is there.
pub struct ContinueElsewhereHandler<'a> {
    turns: ConversationTurns<'a>,
    checkpoints: &'a dyn SessionCheckpointRepository,
}

impl<'a> ContinueElsewhereHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        turns: ConversationTurns<'a>,
        checkpoints: &'a dyn SessionCheckpointRepository,
    ) -> Self {
        Self { turns, checkpoints }
    }

    /// Gives the new conversation, with its agent already at work. When the agent cannot begin,
    /// everything stays as it was.
    pub async fn handle(&self, query: ContinueElsewhereQuery) -> Result<AgentSessionId, PortError> {
        let working = WhileWorking::Refuse;
        let mut before =
            self.turns.quiet(query.project_id.clone(), query.session_id, working).await?;
        let ceiling = PermissionCeiling::from_str_token(&query.permission_ceiling);
        let now = domain_unix_ms(self.turns.clock)?;
        let id = AgentSessionId::new(unique_entity_id("session", now));
        let id = id.map_err(PortError::rejected)?;
        let mut next = AgentSession::create(AgentSessionCreateParams {
            id: id.clone(),
            project_id: before.session.project_id().clone(),
            title: query.title,
            provider_slug: query.provider_slug,
            permission_ceiling: ceiling.map_err(PortError::rejected)?,
            model_id: before.session.model_id().map(str::to_owned),
            reasoning_effort: before.session.reasoning_effort().map(str::to_owned),
            created_at_unix_ms: now,
        })
        .map_err(PortError::rejected)?;
        next.work_in(before.session.copy().cloned());
        self.turns.sessions.save(&next).await?;

        if let Err(error) = self.begin(&query.project_id, &id, query.content).await {
            // Only the document: the copy still belongs to the conversation that has the work.
            self.turns.sessions.delete(next.project_id(), &id).await?;
            return Err(error);
        }
        if before.session.copy().is_some() {
            before.session.work_in(None);
            self.turns.sessions.save(&before.session).await?;
            // They are of the copy: in the project they would undo the work of others.
            self.checkpoints.forget(before.session.id()).await?;
        }
        drop(before);
        Ok(id)
    }

    async fn begin(
        &self,
        project_id: &str,
        id: &AgentSessionId,
        content: String,
    ) -> Result<(), PortError> {
        let working = WhileWorking::Refuse;
        let next = self.turns.quiet(project_id.to_owned(), id.as_str().to_owned(), working).await?;
        let message = TurnMessage {
            role: AgentSessionMessageRole::User,
            content,
            attachments: Vec::new(),
            ceiling: None,
            queued_id: None,
        };
        let ask = |session: &AgentSession| session.next_turn(MAX_CONVERSATION_CHARS);
        self.turns.begin(next, message, ask).await
    }
}
