use clap::Subcommand;

#[derive(Subcommand)]
pub enum QualityCommands {
    /// Project quality summary.
    Summary {
        #[arg(long)]
        project: String,
        #[arg(long)]
        json: bool,
    },
    /// List session metrics.
    List {
        #[arg(long)]
        project: String,
        #[arg(long)]
        json: bool,
    },
    /// Record a session metric row.
    Record {
        #[arg(long)]
        project: String,
        #[arg(long)]
        agent_kind: String,
        #[arg(long, default_value_t = 0)]
        input_tokens: u64,
        #[arg(long, default_value_t = 0)]
        output_tokens: u64,
        #[arg(long, default_value_t = 0)]
        cache_read_tokens: u64,
        #[arg(long, default_value_t = 0.0)]
        cost_usd: f64,
        #[arg(long, default_value = "pass")]
        gate_verdict: String,
        #[arg(long, default_value_t = 0)]
        duration_ms: u64,
        #[arg(long)]
        card_id: Option<String>,
        #[arg(long)]
        json: bool,
    },
}
