//! Session metric transport contract.

use orch_domain::SessionMetricRecord;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Session economics row on the wire.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type, ToSchema)]
pub struct SessionMetricDto {
    /// Metric id.
    pub id: String,
    /// Optional card id.
    pub card_id: Option<String>,
    /// Agent kind slug.
    pub agent_kind_slug: String,
    /// Input tokens.
    #[specta(type = f64)]
    pub input_tokens: u64,
    /// Output tokens.
    #[specta(type = f64)]
    pub output_tokens: u64,
    /// Cache read tokens.
    #[specta(type = f64)]
    pub cache_read_tokens: u64,
    /// USD cost.
    pub cost_usd: f64,
    /// Gate verdict token.
    pub gate_verdict: String,
    /// Duration ms.
    #[specta(type = f64)]
    pub duration_ms: u64,
    /// Recorded at unix ms.
    #[specta(type = f64)]
    pub recorded_at_unix_ms: i64,
}

impl From<SessionMetricRecord> for SessionMetricDto {
    fn from(value: SessionMetricRecord) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            card_id: value.card_id().map(|c| c.as_str().to_owned()),
            agent_kind_slug: value.agent_kind_slug().to_owned(),
            input_tokens: value.input_tokens(),
            output_tokens: value.output_tokens(),
            cache_read_tokens: value.cache_read_tokens(),
            cost_usd: value.cost_usd(),
            gate_verdict: value.gate_verdict().as_str().to_owned(),
            duration_ms: value.duration_ms(),
            recorded_at_unix_ms: value.recorded_at_unix_ms(),
        }
    }
}
