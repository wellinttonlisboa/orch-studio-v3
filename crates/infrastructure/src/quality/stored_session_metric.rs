//! JSONL schema for quality metrics.

/// One persisted session metric line.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct StoredSessionMetric {
    /// Metric id.
    pub id: String,
    /// Optional card id.
    pub card_id: Option<String>,
    /// Agent kind slug.
    pub agent_kind_slug: String,
    /// Input tokens.
    pub input_tokens: u64,
    /// Output tokens.
    pub output_tokens: u64,
    /// Cache read tokens.
    pub cache_read_tokens: u64,
    /// USD cost estimate.
    pub cost_usd: f64,
    /// Gate verdict token.
    pub gate_verdict: String,
    /// Duration in milliseconds.
    pub duration_ms: u64,
    /// Recorded at unix ms.
    pub recorded_at_unix_ms: i64,
}
