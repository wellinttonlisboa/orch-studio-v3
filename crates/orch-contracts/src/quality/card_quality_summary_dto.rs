//! Card quality summary transport contract.

use orch_domain::CardQualitySummary;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

use super::agent_kind_breakdown_dto::AgentKindBreakdownDto;

/// Card economics summary on the wire.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type, ToSchema)]
pub struct CardQualitySummaryDto {
    /// Card id.
    pub card_id: String,
    /// Total runs.
    #[specta(type = f64)]
    pub total_runs: u64,
    /// Total tokens.
    #[specta(type = f64)]
    pub total_tokens: u64,
    /// Total USD cost.
    pub total_cost_usd: f64,
    /// Gate pass rate between 0 and 1.
    pub gate_pass_rate: f64,
    /// Per-agent breakdown.
    pub by_agent_kind: Vec<AgentKindBreakdownDto>,
}

impl From<CardQualitySummary> for CardQualitySummaryDto {
    fn from(value: CardQualitySummary) -> Self {
        Self {
            card_id: value.card_id().to_owned(),
            total_runs: value.total_runs(),
            total_tokens: value.total_tokens(),
            total_cost_usd: value.total_cost_usd(),
            gate_pass_rate: value.gate_pass_rate(),
            by_agent_kind: value
                .by_agent_kind()
                .iter()
                .cloned()
                .map(AgentKindBreakdownDto::from)
                .collect(),
        }
    }
}
