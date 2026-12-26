//! [`AgentSession`] aggregate.

use super::agent_session_create_params::AgentSessionCreateParams;
use super::agent_session_id::AgentSessionId;
use super::agent_session_message::AgentSessionMessage;
use super::agent_session_record::AgentSessionRecord;
use super::agent_session_status::AgentSessionStatus;
use super::error::AgentSessionError;
use crate::project::ProjectId;

/// Persisted free-form agent conversation bound to one project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSession {
    id: AgentSessionId,
    project_id: ProjectId,
    title: String,
    provider_slug: String,
    status: AgentSessionStatus,
    messages: Vec<AgentSessionMessage>,
    created_at_unix_ms: i64,
    updated_at_unix_ms: i64,
}

impl AgentSession {
    /// Creates a new session before the first user message.
    pub fn create(params: AgentSessionCreateParams) -> Result<Self, AgentSessionError> {
        if params.title.trim().is_empty() {
            return Err(AgentSessionError::InvalidTitle(params.title));
        }
        let provider_slug = params.provider_slug;
        if provider_slug.trim().is_empty() {
            return Err(AgentSessionError::InvalidTitle(provider_slug));
        }
        Ok(Self {
            id: params.id,
            project_id: params.project_id,
            title: params.title,
            provider_slug,
            status: AgentSessionStatus::Idle,
            messages: Vec::new(),
            created_at_unix_ms: params.created_at_unix_ms,
            updated_at_unix_ms: params.created_at_unix_ms,
        })
    }

    /// Rehydrates a session from persistence.
    pub fn restore(record: AgentSessionRecord) -> Result<Self, AgentSessionError> {
        if record.title.trim().is_empty() {
            return Err(AgentSessionError::InvalidTitle(record.title));
        }
        Ok(Self {
            id: record.id,
            project_id: record.project_id,
            title: record.title,
            provider_slug: record.provider_slug,
            status: record.status,
            messages: record.messages,
            created_at_unix_ms: record.created_at_unix_ms,
            updated_at_unix_ms: record.updated_at_unix_ms,
        })
    }

    /// Session id.
    #[must_use]
    pub fn id(&self) -> &AgentSessionId {
        &self.id
    }

    /// Owning project.
    #[must_use]
    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }

    /// Display title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Agent provider slug for CLI invocation.
    #[must_use]
    pub fn provider_slug(&self) -> &str {
        &self.provider_slug
    }

    /// Current lifecycle status.
    #[must_use]
    pub const fn status(&self) -> AgentSessionStatus {
        self.status
    }

    /// Transcript rows oldest-first.
    #[must_use]
    pub fn messages(&self) -> &[AgentSessionMessage] {
        &self.messages
    }

    /// Mutable transcript for append during a turn.
    pub fn messages_mut(&mut self) -> &mut Vec<AgentSessionMessage> {
        &mut self.messages
    }

    /// Created at (Unix ms).
    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }

    /// Last updated at (Unix ms).
    #[must_use]
    pub const fn updated_at_unix_ms(&self) -> i64 {
        self.updated_at_unix_ms
    }

    /// Marks the session running.
    pub fn mark_running(&mut self, now_unix_ms: i64) -> Result<(), AgentSessionError> {
        if !matches!(
            self.status,
            AgentSessionStatus::Idle
                | AgentSessionStatus::Completed
                | AgentSessionStatus::Failed
                | AgentSessionStatus::Stopped
        ) {
            return Err(AgentSessionError::IllegalTransition);
        }
        self.status = AgentSessionStatus::Running;
        self.updated_at_unix_ms = now_unix_ms;
        Ok(())
    }

    /// Marks the session idle after a successful turn.
    pub fn mark_idle(&mut self, now_unix_ms: i64) {
        self.status = AgentSessionStatus::Idle;
        self.updated_at_unix_ms = now_unix_ms;
    }

    /// Marks failure state.
    pub fn mark_failed(&mut self, now_unix_ms: i64) {
        self.status = AgentSessionStatus::Failed;
        self.updated_at_unix_ms = now_unix_ms;
    }

    /// Marks user-stopped state.
    pub fn mark_stopped(&mut self, now_unix_ms: i64) {
        self.status = AgentSessionStatus::Stopped;
        self.updated_at_unix_ms = now_unix_ms;
    }

    /// Drops trailing messages after a rewind checkpoint (keeps first `keep_len` rows).
    pub fn truncate_messages(&mut self, keep_len: usize, now_unix_ms: i64) {
        if self.messages.len() > keep_len {
            self.messages.truncate(keep_len);
            self.updated_at_unix_ms = now_unix_ms;
        }
    }
}
