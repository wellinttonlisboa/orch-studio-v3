//! [`SessionMetricDraft`] input bundle for creating a metric row.

use crate::board::CardId;

use super::metric_gate_verdict::MetricGateVerdict;
use super::session_metric_id::SessionMetricId;

/// Fields required to construct a [`super::SessionMetricRecord`].
#[derive(Debug, Clone, PartialEq)]
pub struct SessionMetricDraft {
    /// Unique metric id.
    pub id: SessionMetricId,
    /// Optional card association.
    pub card_id: Option<CardId>,
    /// Agent kind slug string.
    pub agent_kind_slug: String,
    /// Prompt tokens.
    pub input_tokens: u64,
    /// Completion tokens.
    pub output_tokens: u64,
    /// Cache read tokens.
    pub cache_read_tokens: u64,
    /// Estimated USD cost.
    pub cost_usd: f64,
    /// Gate verdict at record time.
    pub gate_verdict: MetricGateVerdict,
    /// Session wall duration.
    pub duration_ms: u64,
    /// Record timestamp.
    pub recorded_at_unix_ms: i64,
}
