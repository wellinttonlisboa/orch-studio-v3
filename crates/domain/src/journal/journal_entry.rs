//! [`JournalEntry`] aggregate.

use crate::board::{CardId, CardStage};
use crate::project::ProjectId;
use crate::terminal::{CliProviderId, TerminalScope, TerminalSessionId};

use super::activity_text::ActivityText;
use super::journal_actor_kind::JournalActorKind;
use super::journal_entry_id::JournalEntryId;
use super::journal_entry_record::JournalEntryRecord;
use super::journal_entry_status::JournalEntryStatus;
use super::journal_source::JournalSource;

/// Persisted command / activity log row.
#[derive(Debug, Clone, PartialEq)]
pub struct JournalEntry {
    id: JournalEntryId,
    source: JournalSource,
    actor_kind: JournalActorKind,
    actor_name: String,
    command_or_title: ActivityText,
    working_directory: String,
    git_branch: Option<String>,
    cli_provider: Option<CliProviderId>,
    scope: Option<TerminalScope>,
    project_id: Option<ProjectId>,
    card_id: Option<CardId>,
    terminal_id: Option<TerminalSessionId>,
    agent_profile_id: Option<String>,
    stage: Option<CardStage>,
    status: JournalEntryStatus,
    exit_code: Option<i32>,
    duration_ms: Option<i64>,
    cost_usd: Option<f64>,
    cost_usd_micros: Option<u64>,
    input_tokens: Option<i64>,
    output_tokens: Option<i64>,
    cache_read_tokens: Option<i64>,
    output_summary: Option<ActivityText>,
    created_at_unix_ms: i64,
}

impl JournalEntry {
    /// Materializes a journal row.
    #[must_use]
    pub fn from_record(record: JournalEntryRecord) -> Self {
        Self {
            id: record.id,
            source: record.source,
            actor_kind: record.actor_kind,
            actor_name: record.actor_name,
            command_or_title: record.command_or_title,
            working_directory: record.working_directory,
            git_branch: record.git_branch,
            cli_provider: record.cli_provider,
            scope: record.scope,
            project_id: record.project_id,
            card_id: record.card_id,
            terminal_id: record.terminal_id,
            agent_profile_id: record.agent_profile_id,
            stage: record.stage,
            status: record.status,
            exit_code: record.exit_code,
            duration_ms: record.duration_ms,
            cost_usd: record.cost_usd,
            cost_usd_micros: record.cost_usd_micros,
            input_tokens: record.input_tokens,
            output_tokens: record.output_tokens,
            cache_read_tokens: record.cache_read_tokens,
            output_summary: record.output_summary,
            created_at_unix_ms: record.created_at_unix_ms,
        }
    }

    /// Row id.
    #[must_use]
    pub fn id(&self) -> &JournalEntryId {
        &self.id
    }

    /// Source.
    #[must_use]
    pub const fn source(&self) -> JournalSource {
        self.source
    }

    /// Actor kind.
    #[must_use]
    pub const fn actor_kind(&self) -> JournalActorKind {
        self.actor_kind
    }

    /// Actor display name.
    #[must_use]
    pub fn actor_name(&self) -> &str {
        &self.actor_name
    }

    /// Command or title.
    #[must_use]
    pub const fn command_or_title(&self) -> &ActivityText {
        &self.command_or_title
    }

    /// Working directory.
    #[must_use]
    pub fn working_directory(&self) -> &str {
        &self.working_directory
    }

    /// Git branch when captured.
    #[must_use]
    pub fn git_branch(&self) -> Option<&str> {
        self.git_branch.as_deref()
    }

    /// CLI provider.
    #[must_use]
    pub fn cli_provider(&self) -> Option<&CliProviderId> {
        self.cli_provider.as_ref()
    }

    /// Scope.
    #[must_use]
    pub const fn scope(&self) -> Option<TerminalScope> {
        self.scope
    }

    /// Project id.
    #[must_use]
    pub fn project_id(&self) -> Option<&ProjectId> {
        self.project_id.as_ref()
    }

    /// Card id.
    #[must_use]
    pub fn card_id(&self) -> Option<&CardId> {
        self.card_id.as_ref()
    }

    /// Terminal session id.
    #[must_use]
    pub fn terminal_id(&self) -> Option<&TerminalSessionId> {
        self.terminal_id.as_ref()
    }

    /// Agent profile id.
    #[must_use]
    pub fn agent_profile_id(&self) -> Option<&str> {
        self.agent_profile_id.as_deref()
    }

    /// Journey stage.
    #[must_use]
    pub const fn stage(&self) -> Option<CardStage> {
        self.stage
    }

    /// Status.
    #[must_use]
    pub const fn status(&self) -> JournalEntryStatus {
        self.status
    }

    /// Exit code.
    #[must_use]
    pub const fn exit_code(&self) -> Option<i32> {
        self.exit_code
    }

    /// Duration ms.
    #[must_use]
    pub const fn duration_ms(&self) -> Option<i64> {
        self.duration_ms
    }

    /// Cost USD.
    #[must_use]
    pub const fn cost_usd(&self) -> Option<f64> {
        self.cost_usd
    }

    /// Cost USD micros.
    #[must_use]
    pub const fn cost_usd_micros(&self) -> Option<u64> {
        self.cost_usd_micros
    }

    /// Input tokens.
    #[must_use]
    pub const fn input_tokens(&self) -> Option<i64> {
        self.input_tokens
    }

    /// Output tokens.
    #[must_use]
    pub const fn output_tokens(&self) -> Option<i64> {
        self.output_tokens
    }

    /// Cache read tokens.
    #[must_use]
    pub const fn cache_read_tokens(&self) -> Option<i64> {
        self.cache_read_tokens
    }

    /// Output summary.
    #[must_use]
    pub const fn output_summary(&self) -> Option<&ActivityText> {
        self.output_summary.as_ref()
    }

    /// Created at Unix ms.
    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }
}
