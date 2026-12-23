//! [`SessionMetricRecord`] economics row for one agent session.

use crate::board::CardId;

use super::error::QualityError;
use super::metric_gate_verdict::MetricGateVerdict;
use super::session_metric_draft::SessionMetricDraft;
use super::session_metric_id::SessionMetricId;

/// Persisted usage and gate economics for a single agent run.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionMetricRecord {
    id: SessionMetricId,
    card_id: Option<CardId>,
    agent_kind_slug: String,
    input_tokens: u64,
    output_tokens: u64,
    cache_read_tokens: u64,
    cost_usd: f64,
    gate_verdict: MetricGateVerdict,
    duration_ms: u64,
    recorded_at_unix_ms: i64,
}

impl SessionMetricRecord {
    /// Creates a validated metric row from a draft bundle.
    pub fn from_draft(draft: SessionMetricDraft) -> Result<Self, QualityError> {
        if draft.agent_kind_slug.trim().is_empty() {
            return Err(QualityError::InvalidAgentKindSlug("empty agent kind".into()));
        }
        if !draft.cost_usd.is_finite() || draft.cost_usd < 0.0 {
            return Err(QualityError::InvalidCostUsd(draft.cost_usd.to_string()));
        }
        Ok(Self {
            id: draft.id,
            card_id: draft.card_id,
            agent_kind_slug: draft.agent_kind_slug,
            input_tokens: draft.input_tokens,
            output_tokens: draft.output_tokens,
            cache_read_tokens: draft.cache_read_tokens,
            cost_usd: draft.cost_usd,
            gate_verdict: draft.gate_verdict,
            duration_ms: draft.duration_ms,
            recorded_at_unix_ms: draft.recorded_at_unix_ms,
        })
    }

    #[must_use]
    /// Returns `id`.
    pub fn id(&self) -> &SessionMetricId {
        &self.id
    }

    #[must_use]
    /// Returns `card_id`.
    pub fn card_id(&self) -> Option<&CardId> {
        self.card_id.as_ref()
    }

    #[must_use]
    /// Returns `agent_kind_slug`.
    pub fn agent_kind_slug(&self) -> &str {
        &self.agent_kind_slug
    }

    #[must_use]
    /// Returns `input_tokens`.
    pub const fn input_tokens(&self) -> u64 {
        self.input_tokens
    }

    #[must_use]
    /// Returns `output_tokens`.
    pub const fn output_tokens(&self) -> u64 {
        self.output_tokens
    }

    #[must_use]
    /// Returns `cache_read_tokens`.
    pub const fn cache_read_tokens(&self) -> u64 {
        self.cache_read_tokens
    }

    #[must_use]
    /// Returns `cost_usd`.
    pub const fn cost_usd(&self) -> f64 {
        self.cost_usd
    }

    #[must_use]
    /// Returns `gate_verdict`.
    pub const fn gate_verdict(&self) -> MetricGateVerdict {
        self.gate_verdict
    }

    #[must_use]
    /// Returns `duration_ms`.
    pub const fn duration_ms(&self) -> u64 {
        self.duration_ms
    }

    #[must_use]
    /// Returns `recorded_at_unix_ms`.
    pub const fn recorded_at_unix_ms(&self) -> i64 {
        self.recorded_at_unix_ms
    }

    #[must_use]
    /// Returns `total_tokens`.
    pub fn total_tokens(&self) -> u64 {
        self.input_tokens.saturating_add(self.output_tokens).saturating_add(self.cache_read_tokens)
    }
}

#[cfg(test)]
mod tests {
    use super::super::error::QualityError;
    use super::super::metric_gate_verdict::MetricGateVerdict;
    use super::super::session_metric_draft::SessionMetricDraft;
    use super::super::session_metric_id::SessionMetricId;
    use super::*;

    fn minimal_draft(agent_kind: &str, cost: f64) -> SessionMetricDraft {
        SessionMetricDraft {
            id: SessionMetricId::new("m-1-0").expect("id"),
            card_id: None,
            agent_kind_slug: agent_kind.to_owned(),
            input_tokens: 0,
            output_tokens: 0,
            cache_read_tokens: 0,
            cost_usd: cost,
            gate_verdict: MetricGateVerdict::Pass,
            duration_ms: 0,
            recorded_at_unix_ms: 0,
        }
    }

    #[test]
    fn rejects_empty_agent_kind_slug() {
        let err = SessionMetricRecord::from_draft(minimal_draft("  ", 0.0)).unwrap_err();
        assert!(matches!(err, QualityError::InvalidAgentKindSlug(_)));
    }

    #[test]
    fn rejects_invalid_cost() {
        let err = SessionMetricRecord::from_draft(minimal_draft("cursor", -1.0)).unwrap_err();
        assert!(matches!(err, QualityError::InvalidCostUsd(_)));
    }
}
