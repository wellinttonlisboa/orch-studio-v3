//! [`AgentSession`] aggregate.

use super::agent_session_create_params::AgentSessionCreateParams;
use super::agent_session_id::AgentSessionId;
use super::agent_session_message::AgentSessionMessage;
use super::agent_session_record::AgentSessionRecord;
use super::agent_session_status::AgentSessionStatus;
use super::cli_session::CliSession;
use super::error::AgentSessionError;
use super::session_copy::SessionCopy;
use super::session_turn_prompt::session_turn_prompt;
use crate::agent_profile::PermissionCeiling;
use crate::agent_run::{AgentMemory, ResumedSession, SessionAsk};
use crate::project::{ProjectId, ProjectPath};

/// Persisted free-form agent conversation bound to one project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSession {
    id: AgentSessionId,
    project_id: ProjectId,
    title: String,
    provider_slug: String,
    permission_ceiling: PermissionCeiling,
    model_id: Option<String>,
    reasoning_effort: Option<String>,
    copy: Option<SessionCopy>,
    status: AgentSessionStatus,
    messages: Vec<AgentSessionMessage>,
    cli_sessions: Vec<CliSession>,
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
            permission_ceiling: params.permission_ceiling,
            model_id: params.model_id,
            reasoning_effort: params.reasoning_effort,
            copy: None,
            status: AgentSessionStatus::Idle,
            messages: Vec::new(),
            cli_sessions: Vec::new(),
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
            permission_ceiling: record.permission_ceiling,
            model_id: record.model_id,
            reasoning_effort: record.reasoning_effort,
            copy: record.copy,
            status: record.status,
            messages: record.messages,
            cli_sessions: record.cli_sessions,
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

    /// What the agent may do without asking.
    #[must_use]
    pub const fn permission_ceiling(&self) -> PermissionCeiling {
        self.permission_ceiling
    }

    /// Model to request; none leaves the choice to the provider.
    #[must_use]
    pub fn model_id(&self) -> Option<&str> {
        self.model_id.as_deref()
    }

    /// Reasoning depth to request; none leaves the choice to the provider.
    #[must_use]
    pub fn reasoning_effort(&self) -> Option<&str> {
        self.reasoning_effort.as_deref()
    }

    /// Picks the model and the effort from the next message on.
    pub fn choose(&mut self, model_id: Option<String>, reasoning_effort: Option<String>) {
        self.model_id = model_id.filter(|own| !own.trim().is_empty());
        self.reasoning_effort = reasoning_effort.filter(|own| !own.trim().is_empty());
    }

    /// Goes on with another CLI. What it does not know yet travels with the next message.
    pub fn work_with(&mut self, provider_slug: String) -> Result<(), AgentSessionError> {
        if provider_slug.trim().is_empty() {
            return Err(AgentSessionError::InvalidTitle(provider_slug));
        }
        self.provider_slug = provider_slug;
        Ok(())
    }

    /// Its own copy of the project, when it has one.
    #[must_use]
    pub const fn copy(&self) -> Option<&SessionCopy> {
        self.copy.as_ref()
    }

    /// Works in a copy of the project from now on, or in the project itself.
    pub fn work_in(&mut self, copy: Option<SessionCopy>) {
        self.copy = copy;
        // A CLI looks for its sessions by the folder where they began.
        self.cli_sessions.clear();
    }

    /// Folder where its agent works.
    #[must_use]
    pub fn working_folder(&self, project: &ProjectPath) -> String {
        let project = std::path::Path::new(project.as_str());
        let folder = self.copy.as_ref().map(|copy| project.join(&copy.folder));
        folder.as_deref().unwrap_or(project).to_string_lossy().into_owned()
    }

    /// Changes what the agent may do, from the next message on.
    pub const fn allow(&mut self, ceiling: PermissionCeiling) {
        self.permission_ceiling = ceiling;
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

    /// What each CLI keeps of the conversation.
    #[must_use]
    pub fn cli_sessions(&self) -> &[CliSession] {
        &self.cli_sessions
    }

    /// What the CLI of the conversation keeps of it.
    #[must_use]
    pub fn cli_session(&self) -> Option<&CliSession> {
        self.cli_sessions.iter().find(|own| own.provider_slug == self.provider_slug)
    }

    /// Takes what a CLI keeps of the conversation in, or that it keeps nothing anymore.
    pub fn keep_cli_session(&mut self, provider_slug: &str, kept: Option<CliSession>) {
        self.cli_sessions.retain(|own| own.provider_slug != provider_slug);
        self.cli_sessions.extend(kept);
    }

    /// What the agent hears for the newest message: everything, for a CLI that begins, and what it
    /// can leave out because it knows the rest already.
    #[must_use]
    pub fn next_turn(&self, max_chars: usize) -> (String, AgentMemory) {
        let whole = session_turn_prompt(&self.messages, max_chars);
        let known = self.cli_session().filter(|own| own.known_messages < self.messages.len());
        let memory = known.map_or(AgentMemory::Begin, |own| {
            let news = session_turn_prompt(&self.messages[own.known_messages..], max_chars);
            Self::going_on(own, SessionAsk::Say(news))
        });
        (whole, memory)
    }

    /// Asks the CLI to sum up what it keeps. Nothing when it keeps nothing, or cannot do it.
    #[must_use]
    pub fn sum_up(&self) -> Option<AgentMemory> {
        let own = self.cli_session().filter(|own| own.sums_up)?;
        Some(Self::going_on(own, SessionAsk::SumUp))
    }

    fn going_on(own: &CliSession, ask: SessionAsk) -> AgentMemory {
        let (id, cost_micro_usd) = (own.id.clone(), own.cost_micro_usd);
        AgentMemory::GoOn(ResumedSession { id, ask, cost_micro_usd })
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
            // What goes away here would still be in the memory of the CLIs.
            self.cli_sessions.clear();
            self.updated_at_unix_ms = now_unix_ms;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent_session::AgentSessionMessageRole::{Assistant, HandOff, SumUp, User};

    fn session(said: &[(super::super::AgentSessionMessageRole, &str)]) -> AgentSession {
        let mut session = AgentSession::create(AgentSessionCreateParams {
            id: AgentSessionId::new("s").expect("id"),
            project_id: ProjectId::new("p").expect("id"),
            title: "t".to_owned(),
            provider_slug: "one".to_owned(),
            permission_ceiling: PermissionCeiling::ReadOnly,
            model_id: None,
            reasoning_effort: None,
            created_at_unix_ms: 1,
        })
        .expect("session");
        let said = said.iter().map(|(role, text)| AgentSessionMessage::new(*role, *text, 1));
        session.messages.extend(said.map(|own| own.expect("message")));
        session
    }

    fn kept(provider: &str, known_messages: usize) -> CliSession {
        CliSession {
            provider_slug: provider.to_owned(),
            id: format!("{provider}-1"),
            known_messages,
            cost_micro_usd: 7,
            sums_up: provider == "one",
        }
    }

    fn news(session: &AgentSession) -> Option<String> {
        match session.next_turn(100).1 {
            AgentMemory::GoOn(ResumedSession { ask: SessionAsk::Say(news), .. }) => Some(news),
            _ => None,
        }
    }

    #[test]
    fn a_cli_hears_only_what_it_does_not_know() {
        let mut own = session(&[(User, "a"), (Assistant, "b"), (User, "c")]);
        assert_eq!(own.next_turn(100).1, AgentMemory::Begin);
        own.keep_cli_session("one", Some(kept("one", 2)));
        assert_eq!(news(&own).as_deref(), Some("c"));
        // Another CLI answered in between.
        own.keep_cli_session("one", Some(kept("one", 1)));
        assert!(news(&own).expect("news").contains("[assistant]\nb"));
        assert!(own.next_turn(100).0.contains("[user]\na"));

        own.work_with("two".to_owned()).expect("cli");
        assert_eq!((news(&own), own.sum_up()), (None, None));
        own.work_with("one".to_owned()).expect("cli");
        assert!(own.sum_up().is_some());
    }

    #[test]
    fn what_is_undone_leaves_the_memory_of_the_clis() {
        let mut own = session(&[(User, "a"), (Assistant, "b"), (User, "c")]);
        own.keep_cli_session("one", Some(kept("one", 2)));
        own.truncate_messages(2, 9);
        assert!(own.cli_sessions().is_empty());
        own.keep_cli_session("one", Some(kept("one", 1)));
        own.work_in(None);
        assert!(own.cli_sessions().is_empty());
    }

    #[test]
    fn agents_never_read_where_a_conversation_was_summed_up() {
        let own = session(&[(User, "a"), (SumUp, "sum_up"), (User, "c")]);
        assert!(!own.next_turn(100).0.contains("sum_up"));
        assert_eq!(session(&[(SumUp, "sum_up"), (User, "c")]).next_turn(100).0, "c");
        let own = session(&[(User, "a"), (HandOff, "sum it"), (Assistant, "all"), (User, "c")]);
        assert!(!own.next_turn(100).0.contains("sum it"));
        assert!(own.next_turn(100).0.contains("[assistant]\nall"));
    }
}
