//! Journal entry transport contract.

use domain::JournalEntry;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::activity_text_dto::ActivityTextDto;

/// Journal row on the wire.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct JournalEntryDto {
    /// Stable entry id.
    pub id: String,
    /// Source channel token.
    pub source: String,
    /// Actor kind token.
    pub actor_kind: String,
    /// Display name for the actor.
    pub actor_name: String,
    /// Command line or action title.
    pub command_or_title: ActivityTextDto,
    /// Working directory path.
    pub working_directory: String,
    /// Optional git branch name.
    pub git_branch: Option<String>,
    /// CLI provider token when applicable.
    pub cli_provider: Option<String>,
    /// Terminal scope token when applicable.
    pub scope: Option<String>,
    /// Linked project id.
    pub project_id: Option<String>,
    /// Linked card id.
    pub card_id: Option<String>,
    /// Linked terminal session id.
    pub terminal_id: Option<String>,
    /// Agent profile id when recorded.
    pub agent_profile_id: Option<String>,
    /// Journey stage token when recorded.
    pub stage: Option<String>,
    /// Outcome status token.
    pub status: String,
    /// Process exit code when known.
    pub exit_code: Option<i32>,
    /// Elapsed time in milliseconds.
    pub duration_ms: Option<i64>,
    /// Estimated cost in USD.
    pub cost_usd: Option<f64>,
    /// Cost in USD micros.
    pub cost_usd_micros: Option<u64>,
    /// Input token count.
    pub input_tokens: Option<i64>,
    /// Output token count.
    pub output_tokens: Option<i64>,
    /// Cache read token count.
    pub cache_read_tokens: Option<i64>,
    /// Short output preview.
    pub output_summary: Option<ActivityTextDto>,
    /// Created-at timestamp (Unix ms).
    pub created_at_unix_ms: i64,
}

impl From<JournalEntry> for JournalEntryDto {
    fn from(value: JournalEntry) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            source: value.source().as_str().to_owned(),
            actor_kind: value.actor_kind().as_str().to_owned(),
            actor_name: value.actor_name().to_owned(),
            command_or_title: value.command_or_title().into(),
            working_directory: value.working_directory().to_owned(),
            git_branch: value.git_branch().map(str::to_owned),
            cli_provider: value.cli_provider().map(|p| p.as_str().to_owned()),
            scope: value.scope().map(|s| s.as_str().to_owned()),
            project_id: value.project_id().map(|id| id.as_str().to_owned()),
            card_id: value.card_id().map(|id| id.as_str().to_owned()),
            terminal_id: value.terminal_id().map(|id| id.as_str().to_owned()),
            agent_profile_id: value.agent_profile_id().map(str::to_owned),
            stage: value.stage().map(|step| step.as_str().to_owned()),
            status: value.status().as_str().to_owned(),
            exit_code: value.exit_code(),
            duration_ms: value.duration_ms(),
            cost_usd: value.cost_usd(),
            cost_usd_micros: value.cost_usd_micros(),
            input_tokens: value.input_tokens(),
            output_tokens: value.output_tokens(),
            cache_read_tokens: value.cache_read_tokens(),
            output_summary: value.output_summary().map(Into::into),
            created_at_unix_ms: value.created_at_unix_ms(),
        }
    }
}
