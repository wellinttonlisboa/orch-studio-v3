//! [`UsageRecord`].

use super::TokenCounts;
use crate::agent_session::AgentSessionId;
use crate::board::{CardId, CardStage};
use crate::project::ProjectId;

/// What an agent worked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsageWork {
    /// A card, and the stage of the run.
    Card(CardId, Option<CardStage>),
    /// A conversation of the app.
    Conversation(AgentSessionId),
    /// A CLI that the person used by themselves.
    Outside,
}

/// Tokens that an agent consumed at some moment.
#[derive(Debug, Clone, PartialEq)]
pub struct UsageRecord {
    /// When.
    pub at_unix_ms: u64,
    /// Slug of the CLI.
    pub provider: String,
    /// Name of the model, when the CLI tells it.
    pub model: Option<String>,
    /// None when it was in a folder of no project.
    pub project_id: Option<ProjectId>,
    /// What it was for.
    pub work: UsageWork,
    /// None when the CLI told nothing.
    pub tokens: Option<TokenCounts>,
    /// The estimate of the CLI, when it makes one.
    pub told_cost_usd: Option<f64>,
    /// Whether the tokens are of the whole work.
    pub is_final: bool,
}
