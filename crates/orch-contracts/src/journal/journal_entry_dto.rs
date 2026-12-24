//! Journal entry transport contract.

use orch_domain::JournalEntry;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Journal row on the wire.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct JournalEntryDto {
    pub id: String,
    pub source: String,
    pub actor_kind: String,
    pub actor_name: String,
    pub command_or_title: String,
    pub working_directory: String,
    pub git_branch: Option<String>,
    pub cli_provider: Option<String>,
    pub scope: Option<String>,
    pub project_id: Option<String>,
    pub card_id: Option<String>,
    pub terminal_id: Option<String>,
    pub status: String,
    pub exit_code: Option<i32>,
    pub duration_ms: Option<i64>,
    pub cost_usd: Option<f64>,
    pub input_tokens: Option<i64>,
    pub output_tokens: Option<i64>,
    pub cache_read_tokens: Option<i64>,
    pub output_summary: Option<String>,
    pub created_at_unix_ms: i64,
}

impl From<JournalEntry> for JournalEntryDto {
    fn from(value: JournalEntry) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            source: value.source().as_str().to_owned(),
            actor_kind: value.actor_kind().as_str().to_owned(),
            actor_name: value.actor_name().to_owned(),
            command_or_title: value.command_or_title().to_owned(),
            working_directory: value.working_directory().to_owned(),
            git_branch: value.git_branch().map(str::to_owned),
            cli_provider: value.cli_provider().map(|p| p.as_str().to_owned()),
            scope: value.scope().map(|s| s.as_str().to_owned()),
            project_id: value.project_id().map(|id| id.as_str().to_owned()),
            card_id: value.card_id().map(|id| id.as_str().to_owned()),
            terminal_id: value.terminal_id().map(|id| id.as_str().to_owned()),
            status: value.status().as_str().to_owned(),
            exit_code: value.exit_code(),
            duration_ms: value.duration_ms(),
            cost_usd: value.cost_usd(),
            input_tokens: value.input_tokens(),
            output_tokens: value.output_tokens(),
            cache_read_tokens: value.cache_read_tokens(),
            output_summary: value.output_summary().map(str::to_owned),
            created_at_unix_ms: value.created_at_unix_ms(),
        }
    }
}
