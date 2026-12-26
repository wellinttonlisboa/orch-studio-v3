//! [`StartTerminalSessionHandler`].

use crate::agent::ports::AgentRegistry;
use crate::journal::use_cases::record_journal_entry::{JournalWriteDeps, record_with_redaction};
use crate::shared::ports::{Clock, PortError};
use crate::terminal::ports::{
    PtyRunner, ShellWorkingDirectoryResolver, SpawnPtyRequest, TerminalSessionStore,
};
use orch_domain::{
    AgentKindSlug, CardId, CliProviderId, JournalActorKind, JournalEntryId, JournalEntryRecord,
    JournalEntryStatus, JournalSource, ProjectId, ShellWorkingDirectory, TerminalScope,
    TerminalSession, TerminalSessionCreateParams, TerminalSessionId, TerminalSessionTitle,
};

/// Starts an interactive PTY in a project or global directory.
pub struct StartTerminalSessionQuery {
    /// When set, cwd resolves under this project.
    pub project_id: Option<String>,
    /// Optional relative (project) or absolute (global) working directory.
    pub working_directory: Option<String>,
    /// When set, launches the detected agent CLI binary (legacy alias).
    pub agent_slug: Option<String>,
    /// Active CLI id or `shell`.
    pub cli_provider: Option<String>,
    /// Tab title override.
    pub title: Option<String>,
    /// Scope token: `project`, `card`, or `generic`.
    pub scope: Option<String>,
    /// Linked board card id when scoped to a card.
    pub card_id: Option<String>,
}

/// Started session metadata.
/// Result payload.
pub struct StartTerminalSessionOutput {
    pub session: TerminalSession,
}

/// Spawns an agent or shell PTY for a project or global cwd.
pub struct StartTerminalSessionHandler<'a> {
    agents: &'a dyn AgentRegistry,
    pty: &'a dyn PtyRunner,
    store: &'a dyn TerminalSessionStore,
    journal_write: JournalWriteDeps<'a>,
    clock: &'a dyn Clock,
    cwd_resolver: &'a dyn ShellWorkingDirectoryResolver,
}

impl<'a> StartTerminalSessionHandler<'a> {
    #[must_use]
    pub fn new(
        agents: &'a dyn AgentRegistry,
        pty: &'a dyn PtyRunner,
        store: &'a dyn TerminalSessionStore,
        journal_write: JournalWriteDeps<'a>,
        clock: &'a dyn Clock,
        cwd_resolver: &'a dyn ShellWorkingDirectoryResolver,
    ) -> Self {
        Self { agents, pty, store, journal_write, clock, cwd_resolver }
    }

    pub async fn handle(
        &self,
        query: StartTerminalSessionQuery,
    ) -> Result<StartTerminalSessionOutput, PortError> {
        let project_id = match query.project_id {
            Some(raw) => {
                Some(ProjectId::new(raw).map_err(|e| PortError::Validation(e.to_string()))?)
            }
            None => None,
        };
        let card_id = match query.card_id {
            Some(raw) => Some(CardId::new(raw).map_err(|e| PortError::Validation(e.to_string()))?),
            None => None,
        };
        let working_directory = match query.working_directory {
            Some(raw) => Some(
                ShellWorkingDirectory::new(raw)
                    .map_err(|e| PortError::Validation(e.to_string()))?,
            ),
            None => None,
        };
        let cwd =
            self.cwd_resolver.resolve(project_id.as_ref(), working_directory.as_ref()).await?;

        let created_at_unix_ms = i64::try_from(self.clock.unix_millis())
            .map_err(|e| PortError::Validation(format!("clock millis: {e}")))?;
        let session_id = TerminalSessionId::new(format!("term-{created_at_unix_ms}"))
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let session_cwd = ShellWorkingDirectory::new(cwd.as_str())
            .map_err(|e| PortError::Validation(e.to_string()))?;

        let provider_raw = query
            .cli_provider
            .or(query.agent_slug)
            .unwrap_or_else(|| CliProviderId::SHELL.to_owned());
        let cli_provider = CliProviderId::new(provider_raw.clone())
            .map_err(|e| PortError::Validation(e.to_string()))?;

        let scope = parse_scope(query.scope.as_deref(), project_id.as_ref(), card_id.as_ref())?;

        let mut agent_slug: Option<AgentKindSlug> = None;
        let mut program = String::new();
        let args = Vec::new();

        if cli_provider.as_str() != CliProviderId::SHELL {
            let slug = AgentKindSlug::new(cli_provider.as_str().to_owned())
                .map_err(|e| PortError::Validation(e.to_string()))?;
            let slug_str = slug.as_str();
            let provider = self
                .agents
                .providers()
                .iter()
                .find(|p| p.kind().slug().as_str() == slug_str)
                .ok_or_else(|| PortError::Validation(format!("unknown agent slug: {slug_str}")))?;
            let detected = provider.detect().await?;
            program = detected
                .executable_path()
                .ok_or_else(|| PortError::Agent(format!("agent not installed: {slug_str}")))?
                .to_owned();
            agent_slug = Some(slug);
        }

        let title_raw = query.title.unwrap_or_else(|| {
            if cli_provider.as_str() == CliProviderId::SHELL {
                "Shell".to_owned()
            } else {
                cli_provider.as_str().to_owned()
            }
        });
        let title = TerminalSessionTitle::new(title_raw)
            .map_err(|e| PortError::Validation(e.to_string()))?;

        let create_params = TerminalSessionCreateParams {
            id: session_id.clone(),
            title,
            cli_provider: cli_provider.clone(),
            scope,
            project_id: project_id.clone(),
            card_id: card_id.clone(),
            working_directory: session_cwd,
            created_at_unix_ms,
        };
        let request =
            SpawnPtyRequest { create_params, working_directory: cwd, agent_slug, program, args };

        let session = self.pty.spawn(request).await?;
        self.store.save(&session).await?;

        let journal_id = JournalEntryId::new(format!("journal-{created_at_unix_ms}"))
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let record = JournalEntryRecord {
            id: journal_id,
            source: JournalSource::Terminal,
            actor_kind: JournalActorKind::User,
            actor_name: "You".to_owned(),
            command_or_title: session.title().as_str().to_owned(),
            working_directory: session.working_directory().as_str().to_owned(),
            git_branch: None,
            cli_provider: Some(cli_provider),
            scope: Some(scope),
            project_id,
            card_id,
            terminal_id: Some(session_id),
            agent_profile_id: None,
            stage: None,
            status: JournalEntryStatus::Running,
            exit_code: None,
            duration_ms: None,
            cost_usd: None,
            cost_usd_micros: None,
            input_tokens: None,
            output_tokens: None,
            cache_read_tokens: None,
            output_summary: None,
            created_at_unix_ms,
        };
        let _ = record_with_redaction(&self.journal_write, record).await?;

        Ok(StartTerminalSessionOutput { session })
    }
}

fn parse_scope(
    raw: Option<&str>,
    project_id: Option<&ProjectId>,
    card_id: Option<&CardId>,
) -> Result<TerminalScope, PortError> {
    if let Some(token) = raw {
        return TerminalScope::parse(token)
            .ok_or_else(|| PortError::Validation(format!("invalid scope: {token}")));
    }
    if card_id.is_some() {
        return Ok(TerminalScope::Card);
    }
    if project_id.is_some() {
        return Ok(TerminalScope::Project);
    }
    Ok(TerminalScope::Generic)
}
