//! Agent run wire types.

use orch_domain::AgentRunSnapshot;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct AgentRunSnapshotDto {
    pub id: String,
    pub card_id: String,
    pub phase: String,
    pub provider_slug: String,
    pub status: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub estimated_cost_usd: f64,
    pub current_task: String,
    pub started_at_unix_ms: u64,
}

impl From<AgentRunSnapshot> for AgentRunSnapshotDto {
    fn from(s: AgentRunSnapshot) -> Self {
        Self {
            id: s.id().as_str().to_owned(),
            card_id: s.card_id().as_str().to_owned(),
            phase: s.phase().as_str().to_owned(),
            provider_slug: s.provider_slug().to_owned(),
            status: s.status().as_str().to_owned(),
            input_tokens: s.input_tokens(),
            output_tokens: s.output_tokens(),
            estimated_cost_usd: s.estimated_cost_usd(),
            current_task: s.current_task().to_owned(),
            started_at_unix_ms: s.started_at_unix_ms(),
        }
    }
}

impl From<&AgentRunSnapshot> for AgentRunSnapshotDto {
    fn from(s: &AgentRunSnapshot) -> Self {
        Self::from(s.clone())
    }
}
