//! Query input for recording session metrics.

/// Appends one session economics row.
pub struct RecordSessionMetricQuery {
    /// Registered project id.
    pub project_id: String,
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
    /// Estimated USD cost.
    pub cost_usd: f64,
    /// Gate verdict token.
    pub gate_verdict: String,
    /// Wall duration in milliseconds.
    pub duration_ms: u64,
}
