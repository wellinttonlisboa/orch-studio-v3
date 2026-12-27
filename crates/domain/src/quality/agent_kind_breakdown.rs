//! [`AgentKindBreakdown`] aggregated economics per agent CLI.

/// Token and cost totals for one agent kind slug.
#[derive(Debug, Clone, PartialEq)]
pub struct AgentKindBreakdown {
    agent_kind_slug: String,
    run_count: u64,
    total_tokens: u64,
    total_cost_usd: f64,
    gate_pass_count: u64,
}

impl AgentKindBreakdown {
    /// Creates a breakdown row.
    pub fn new(
        agent_kind_slug: impl Into<String>,
        run_count: u64,
        total_tokens: u64,
        total_cost_usd: f64,
        gate_pass_count: u64,
    ) -> Self {
        Self {
            agent_kind_slug: agent_kind_slug.into(),
            run_count,
            total_tokens,
            total_cost_usd,
            gate_pass_count,
        }
    }

    #[must_use]
    /// Returns `agent_kind_slug`.
    pub fn agent_kind_slug(&self) -> &str {
        &self.agent_kind_slug
    }

    #[must_use]
    /// Returns `run_count`.
    pub const fn run_count(&self) -> u64 {
        self.run_count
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
    /// Returns `gate_pass_count`.
    pub const fn gate_pass_count(&self) -> u64 {
        self.gate_pass_count
    }
}
