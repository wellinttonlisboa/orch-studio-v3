//! Agent run wire types.

use application::agent_run::AgentRunSummary;
use domain::{AgentRunFailure, AgentRunOwner, AgentRunRecord, AgentRunSnapshot};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::agent_item_dto::{AgentItemDto, AgentUsageDto, ContextWindowDto, UsageLimitDto};

/// A run and where it stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentRunSnapshotDto {
    pub id: String,
    /// The card or the conversation that the agent works for.
    pub card_id: Option<String>,
    pub conversation_id: Option<String>,
    /// Stage of the card.
    pub stage: Option<String>,
    pub provider_slug: String,
    pub status: String,
    /// Whether a person may answer while the agent works.
    pub takes_answers: bool,
    /// Whether the agent stands still until a person answers.
    pub waits_for_person: bool,
    pub started_at_unix_ms: u64,
    pub finished_at_unix_ms: Option<u64>,
}

/// Why a run failed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentRunFailureDto {
    /// Stable, translatable code.
    pub code: String,
    /// Name or number that the message mentions, or empty.
    pub subject: String,
}

/// A run in the list of a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct AgentRunSummaryDto {
    pub run: AgentRunSnapshotDto,
    pub usage: AgentUsageDto,
    pub context: Option<ContextWindowDto>,
    pub model: Option<String>,
    /// How many things it did, words aside.
    pub actions: u32,
    pub changed_files: u32,
    pub failure: Option<AgentRunFailureDto>,
}

/// A run and all that it did until now.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct AgentRunOutputDto {
    pub run: AgentRunSnapshotDto,
    pub items: Vec<AgentItemDto>,
    pub usage: AgentUsageDto,
    pub context: Option<ContextWindowDto>,
    pub limit: Option<UsageLimitDto>,
    pub model: Option<String>,
    /// The end of what the program wrote.
    pub raw: String,
    pub failure: Option<AgentRunFailureDto>,
}

impl From<AgentRunSnapshot> for AgentRunSnapshotDto {
    fn from(s: AgentRunSnapshot) -> Self {
        let (card_id, conversation_id) = match s.owner() {
            AgentRunOwner::Card(id) => (Some(id.as_str().to_owned()), None),
            AgentRunOwner::Conversation(id) => (None, Some(id.as_str().to_owned())),
        };
        Self {
            id: s.id().as_str().to_owned(),
            card_id,
            conversation_id,
            stage: s.stage().map(|stage| stage.as_str().to_owned()),
            provider_slug: s.provider_slug().to_owned(),
            status: s.status().as_str().to_owned(),
            takes_answers: s.takes_answers(),
            waits_for_person: s.waits_for_person(),
            started_at_unix_ms: s.started_at_unix_ms(),
            finished_at_unix_ms: s.finished_at_unix_ms(),
        }
    }
}

impl From<AgentRunFailure> for AgentRunFailureDto {
    fn from(failure: AgentRunFailure) -> Self {
        Self { code: failure.code, subject: failure.subject }
    }
}

impl From<AgentRunSummary> for AgentRunSummaryDto {
    fn from(summary: AgentRunSummary) -> Self {
        Self {
            run: summary.snapshot.into(),
            usage: summary.usage.into(),
            context: summary.context.map(Into::into),
            model: summary.model,
            actions: summary.actions,
            changed_files: summary.changed_files,
            failure: summary.failure.map(Into::into),
        }
    }
}

impl From<AgentRunRecord> for AgentRunOutputDto {
    fn from(record: AgentRunRecord) -> Self {
        Self {
            run: record.snapshot.into(),
            items: record.log.items.into_iter().map(Into::into).collect(),
            usage: record.log.usage.into(),
            context: record.log.context.map(Into::into),
            limit: record.log.limit.map(Into::into),
            model: record.log.model,
            raw: record.raw,
            failure: record.failure.map(Into::into),
        }
    }
}
