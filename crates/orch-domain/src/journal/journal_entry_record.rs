//! [`JournalEntryRecord`] construction input.

use crate::board::CardId;
use crate::project::ProjectId;
use crate::terminal::{CliProviderId, TerminalScope, TerminalSessionId};

use super::journal_actor_kind::JournalActorKind;
use super::journal_entry_id::JournalEntryId;
use super::journal_entry_status::JournalEntryStatus;
use super::journal_source::JournalSource;

/// Inputs for materializing a [`super::JournalEntry`].
#[derive(Debug, Clone)]
pub struct JournalEntryRecord {
    /// Row id.
    pub id: JournalEntryId,
    /// Source channel.
    pub source: JournalSource,
    /// Actor kind.
    pub actor_kind: JournalActorKind,
    /// Display name.
    pub actor_name: String,
    /// Command or title.
    pub command_or_title: String,
    /// Working directory path.
    pub working_directory: String,
    /// Optional git branch.
    pub git_branch: Option<String>,
    /// Active CLI when relevant.
    pub cli_provider: Option<CliProviderId>,
    /// Terminal scope when relevant.
    pub scope: Option<TerminalScope>,
    /// Linked project.
    pub project_id: Option<ProjectId>,
    /// Linked card.
    pub card_id: Option<CardId>,
    /// Linked terminal session.
    pub terminal_id: Option<TerminalSessionId>,
    /// Outcome.
    pub status: JournalEntryStatus,
    /// Exit code when known.
    pub exit_code: Option<i32>,
    /// Duration millis.
    pub duration_ms: Option<i64>,
    /// Cost in USD.
    pub cost_usd: Option<f64>,
    /// Input token count.
    pub input_tokens: Option<i64>,
    /// Output token count.
    pub output_tokens: Option<i64>,
    /// Cache read tokens.
    pub cache_read_tokens: Option<i64>,
    /// Short output preview.
    pub output_summary: Option<String>,
    /// Created at Unix ms.
    pub created_at_unix_ms: i64,
}
