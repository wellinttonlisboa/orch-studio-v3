//! [`CardQualitySummary`] roll-up for one board card.

use super::agent_kind_breakdown::AgentKindBreakdown;

/// Aggregated economics and gate outcomes scoped to a single card.
#[derive(Debug, Clone, PartialEq)]
pub struct CardQualitySummary {
    card_id: String,
    total_runs: u64,
    total_tokens: u64,
    total_cost_usd: f64,
    gate_pass_rate: f64,
    by_agent_kind: Vec<AgentKindBreakdown>,
}

impl CardQualitySummary {
    /// Builds a card summary.
    pub fn new(
        card_id: impl Into<String>,
        total_runs: u64,
        total_tokens: u64,
        total_cost_usd: f64,
        gate_pass_rate: f64,
        by_agent_kind: Vec<AgentKindBreakdown>,
    ) -> Self {
        Self {
            card_id: card_id.into(),
            total_runs,
            total_tokens,
            total_cost_usd,
            gate_pass_rate,
            by_agent_kind,
        }
    }

    #[must_use]
    /// Returns `card_id`.
    pub fn card_id(&self) -> &str {
        &self.card_id
    }

    #[must_use]
    /// Returns `total_runs`.
    pub const fn total_runs(&self) -> u64 {
        self.total_runs
    }

    #[must_use]
    /// Returns `total_tokens`.
    pub const fn total_tokens(&self) -> u64 {
        self.total_tokens
    }

    #[must_use]
    /// Returns `total_cost_usd`.
    pub const fn total_cost_usd(&self) -> f64 {
        self.total_cost_usd
    }

    #[must_use]
    /// Returns `gate_pass_rate`.
    pub const fn gate_pass_rate(&self) -> f64 {
        self.gate_pass_rate
    }

    #[must_use]
    /// Returns `by_agent_kind`.
    pub fn by_agent_kind(&self) -> &[AgentKindBreakdown] {
        &self.by_agent_kind
    }
}
