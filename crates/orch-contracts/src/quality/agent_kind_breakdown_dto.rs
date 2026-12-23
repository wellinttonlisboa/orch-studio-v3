//! Agent kind breakdown transport contract.

use orch_domain::AgentKindBreakdown;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Per-agent economics roll-up on the wire.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type, ToSchema)]
pub struct AgentKindBreakdownDto {
    /// Agent kind slug.
    pub agent_kind_slug: String,
    /// Number of runs.
    #[specta(type = f64)]
    pub run_count: u64,
    /// Total tokens.
    #[specta(type = f64)]
    pub total_tokens: u64,
    /// Total USD cost.
    pub total_cost_usd: f64,
    /// Gate pass count.
    #[specta(type = f64)]
    pub gate_pass_count: u64,
}

impl From<AgentKindBreakdown> for AgentKindBreakdownDto {
    fn from(value: AgentKindBreakdown) -> Self {
        Self {
            agent_kind_slug: value.agent_kind_slug().to_owned(),
            run_count: value.run_count(),
            total_tokens: value.total_tokens(),
            total_cost_usd: value.total_cost_usd(),
            gate_pass_count: value.gate_pass_count(),
        }
    }
}
