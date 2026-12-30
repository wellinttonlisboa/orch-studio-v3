//! [`SqliteAgentSessionRepository`].

use application::agent_session::ports::AgentSessionRepository;
use application::shared::ports::PortError;
use domain::{
    AgentRunId, AgentSession, AgentSessionId, AgentSessionMessage, AgentSessionMessageRole,
    AgentSessionRecord, AgentSessionStatus, CliSession, PermissionCeiling, ProjectId, SessionCopy,
};

use super::stored_agent_session::{
    StoredAgentSession, StoredAgentSessionMessage, StoredCliSession, StoredRecalledPiece,
    StoredSessionCopy,
};
use super::stored_attachment::StoredAttachment;
use crate::shared::database::{Database, Records};

/// Conversations with agents, by project.
pub struct SqliteAgentSessionRepository {
    sessions: Records<StoredAgentSession>,
}

impl SqliteAgentSessionRepository {
    /// Works on the database of this machine.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { sessions: Records::new(database, "agent_session") }
    }

    fn from_row(row: StoredAgentSession) -> Result<AgentSession, PortError> {
        let id = AgentSessionId::new(row.id).map_err(|e| PortError::Repository(e.to_string()))?;
        let project_id =
            ProjectId::new(row.project_id).map_err(|e| PortError::Repository(e.to_string()))?;
        let status = AgentSessionStatus::from_str_token(&row.status)
            .map_err(|e| PortError::Repository(e.to_string()))?;
        let permission_ceiling = PermissionCeiling::from_str_token(&row.permission_ceiling)
            .map_err(|e| PortError::Repository(e.to_string()))?;
        let messages = row
            .messages
            .into_iter()
            .map(|m| {
                let role = AgentSessionMessageRole::from_str_token(&m.role)
                    .map_err(|e| PortError::Repository(e.to_string()))?;
                let run_id = m.run_id.and_then(|id| AgentRunId::new(id).ok());
                let attachments = m.attachments.into_iter().filter_map(StoredAttachment::read);
                let attachments = attachments.collect();
                let recalled = m.recalled.into_iter().filter_map(StoredRecalledPiece::read);
                let recalled = recalled.collect();
                AgentSessionMessage::new(role, m.content, m.created_at_unix_ms)
                    .map(|message| message.of_run(run_id).with(attachments).recalling(recalled))
                    .map_err(|e| PortError::Repository(e.to_string()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        AgentSession::restore(AgentSessionRecord {
            id,
            project_id,
            title: row.title,
            provider_slug: row.provider_slug,
            permission_ceiling,
            model_id: row.model_id,
            reasoning_effort: row.reasoning_effort,
            copy: row.copy.map(|copy| SessionCopy {
                folder: copy.folder,
                branch: copy.branch,
                base_sha: copy.base_sha,
            }),
            status,
            messages,
            cli_sessions: row
                .cli_sessions
                .into_iter()
                .map(|own| CliSession {
                    provider_slug: own.provider_slug,
                    id: own.id,
                    known_messages: own.known_messages,
                    cost_micro_usd: own.cost_micro_usd,
                    sums_up: own.sums_up,
                })
                .collect(),
            created_at_unix_ms: row.created_at_unix_ms,
            updated_at_unix_ms: row.updated_at_unix_ms,
        })
        .map_err(|e| PortError::Repository(e.to_string()))
    }

    fn to_row(session: &AgentSession) -> StoredAgentSession {
        StoredAgentSession {
            id: session.id().as_str().to_owned(),
            project_id: session.project_id().as_str().to_owned(),
            title: session.title().to_owned(),
            provider_slug: session.provider_slug().to_owned(),
            permission_ceiling: session.permission_ceiling().as_str().to_owned(),
            model_id: session.model_id().map(str::to_owned),
            reasoning_effort: session.reasoning_effort().map(str::to_owned),
            copy: session.copy().map(|copy| StoredSessionCopy {
                folder: copy.folder.clone(),
                branch: copy.branch.clone(),
                base_sha: copy.base_sha.clone(),
            }),
            status: session.status().as_str().to_owned(),
            messages: session
                .messages()
                .iter()
                .map(|m| StoredAgentSessionMessage {
                    role: m.role().as_str().to_owned(),
                    content: m.content().to_owned(),
                    created_at_unix_ms: m.created_at_unix_ms(),
                    run_id: m.run_id().map(|id| id.as_str().to_owned()),
                    attachments: m.attachments().iter().cloned().map(Into::into).collect(),
                    recalled: m.recalled().iter().map(Into::into).collect(),
                })
                .collect(),
            cli_sessions: session
                .cli_sessions()
                .iter()
                .map(|own| StoredCliSession {
                    provider_slug: own.provider_slug.clone(),
                    id: own.id.clone(),
                    known_messages: own.known_messages,
                    cost_micro_usd: own.cost_micro_usd,
                    sums_up: own.sums_up,
                })
                .collect(),
            created_at_unix_ms: session.created_at_unix_ms(),
            updated_at_unix_ms: session.updated_at_unix_ms(),
        }
    }
}

#[async_trait::async_trait]
impl AgentSessionRepository for SqliteAgentSessionRepository {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<AgentSession>, PortError> {
        let rows = self.sessions.all(project_id.as_str()).await?;
        let mut out = rows.into_iter().map(Self::from_row).collect::<Result<Vec<_>, _>>()?;
        out.sort_by_key(|session| std::cmp::Reverse(session.updated_at_unix_ms()));
        Ok(out)
    }

    async fn get(
        &self,
        project_id: &ProjectId,
        session_id: &AgentSessionId,
    ) -> Result<Option<AgentSession>, PortError> {
        let found = self.sessions.find(project_id.as_str(), session_id.as_str()).await?;
        found.map(Self::from_row).transpose()
    }

    async fn save(&self, session: &AgentSession) -> Result<(), PortError> {
        let row = Self::to_row(session);
        self.sessions.save(session.project_id().as_str(), session.id().as_str(), &row).await
    }

    async fn delete(
        &self,
        project_id: &ProjectId,
        session_id: &AgentSessionId,
    ) -> Result<(), PortError> {
        self.sessions.delete(project_id.as_str(), session_id.as_str()).await.map(drop)
    }

    async fn find_by_id(
        &self,
        session_id: &AgentSessionId,
    ) -> Result<Option<AgentSession>, PortError> {
        let found = self.sessions.find_anywhere(session_id.as_str()).await?;
        found.map(Self::from_row).transpose()
    }
}
