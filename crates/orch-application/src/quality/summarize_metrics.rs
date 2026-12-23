//! Pure aggregation of session metrics into summaries.

use std::collections::BTreeMap;

use orch_domain::{
    AgentKindBreakdown, CardQualitySummary, MetricGateVerdict, ProjectQualitySummary,
    SessionMetricRecord,
};

/// Builds a project-level summary from metric rows.
pub fn project_summary(records: &[SessionMetricRecord]) -> ProjectQualitySummary {
    let (total_runs, total_tokens, total_cost_usd, gate_pass_rate, by_agent_kind) =
        aggregate(records);
    ProjectQualitySummary::new(
        total_runs,
        total_tokens,
        total_cost_usd,
        gate_pass_rate,
        by_agent_kind,
    )
}

/// Builds a card-scoped summary from metric rows.
pub fn card_summary(card_id: &str, records: &[SessionMetricRecord]) -> CardQualitySummary {
    let (total_runs, total_tokens, total_cost_usd, gate_pass_rate, by_agent_kind) =
        aggregate(records);
    CardQualitySummary::new(
        card_id,
        total_runs,
        total_tokens,
        total_cost_usd,
        gate_pass_rate,
        by_agent_kind,
    )
}

fn pass_rate(pass: u64, total: u64) -> f64 {
    if total == 0 {
        return 0.0;
    }
    let parts_per_million = pass.saturating_mul(1_000_000).saturating_div(total);
    let parts = u32::try_from(parts_per_million).unwrap_or(u32::MAX);
    f64::from(parts) / 1_000_000_f64
}

fn aggregate(records: &[SessionMetricRecord]) -> (u64, u64, f64, f64, Vec<AgentKindBreakdown>) {
    let total_runs = records.len() as u64;
    let mut total_tokens = 0_u64;
    let mut total_cost_usd = 0.0_f64;
    let mut gate_pass = 0_u64;
    let mut by_kind: BTreeMap<String, (u64, u64, f64, u64)> = BTreeMap::new();

    for record in records {
        total_tokens = total_tokens.saturating_add(record.total_tokens());
        total_cost_usd += record.cost_usd();
        if record.gate_verdict() == MetricGateVerdict::Pass {
            gate_pass = gate_pass.saturating_add(1);
        }
        let entry = by_kind.entry(record.agent_kind_slug().to_owned()).or_insert((0, 0, 0.0, 0));
        entry.0 = entry.0.saturating_add(1);
        entry.1 = entry.1.saturating_add(record.total_tokens());
        entry.2 += record.cost_usd();
        if record.gate_verdict() == MetricGateVerdict::Pass {
            entry.3 = entry.3.saturating_add(1);
        }
    }

    let gate_pass_rate = pass_rate(gate_pass, total_runs);

    let by_agent_kind = by_kind
        .into_iter()
        .map(|(slug, (run_count, tokens, cost, passes))| {
            AgentKindBreakdown::new(slug, run_count, tokens, cost, passes)
        })
        .collect();

    (total_runs, total_tokens, total_cost_usd, gate_pass_rate, by_agent_kind)
}
