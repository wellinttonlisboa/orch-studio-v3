//! `orch quality` handlers.

use orch_application::quality::use_cases::{
    GetProjectQualitySummaryHandler, GetProjectQualitySummaryQuery, ListSessionMetricsHandler,
    ListSessionMetricsQuery, RecordSessionMetricHandler, RecordSessionMetricQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::quality::{ProjectQualitySummaryDto, SessionMetricDto};

/// Payload for `orch quality record`.
pub struct QualityRecordArgs {
    /// Registered project id.
    pub project: String,
    /// Agent kind slug.
    pub agent_kind: String,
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
    /// Optional card id.
    pub card_id: Option<String>,
    /// Emit JSON output.
    pub json: bool,
}

pub async fn run_summary(rt: &OrchRuntime, project: String, json: bool) {
    let handler = GetProjectQualitySummaryHandler::new(rt.projects(), rt.session_metrics());
    match handler.handle(GetProjectQualitySummaryQuery { project_id: project }).await {
        Ok(out) => {
            let dto = ProjectQualitySummaryDto::from(out.summary);
            if json {
                println!("{}", serde_json::to_string_pretty(&dto).unwrap_or_default());
            } else {
                println!(
                    "runs={} tokens={} cost_usd={:.4} pass_rate={:.2}",
                    dto.total_runs, dto.total_tokens, dto.total_cost_usd, dto.gate_pass_rate
                );
            }
        }
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}

pub async fn run_list(rt: &OrchRuntime, project: String, json: bool) {
    let handler = ListSessionMetricsHandler::new(rt.projects(), rt.session_metrics());
    match handler.handle(ListSessionMetricsQuery { project_id: project }).await {
        Ok(out) => {
            let dtos: Vec<SessionMetricDto> =
                out.items.into_iter().map(SessionMetricDto::from).collect();
            if json {
                println!("{}", serde_json::to_string_pretty(&dtos).unwrap_or_default());
            } else {
                for row in dtos {
                    println!(
                        "{} {} ${:.4} {}",
                        row.id, row.agent_kind_slug, row.cost_usd, row.gate_verdict
                    );
                }
            }
        }
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}

pub async fn run_record(rt: &OrchRuntime, args: QualityRecordArgs) {
    let handler = RecordSessionMetricHandler::new(rt.projects(), rt.session_metrics(), rt.clock());
    match handler
        .handle(RecordSessionMetricQuery {
            project_id: args.project,
            card_id: args.card_id,
            agent_kind_slug: args.agent_kind,
            input_tokens: args.input_tokens,
            output_tokens: args.output_tokens,
            cache_read_tokens: args.cache_read_tokens,
            cost_usd: args.cost_usd,
            gate_verdict: args.gate_verdict,
            duration_ms: args.duration_ms,
        })
        .await
    {
        Ok(out) => {
            let dto = SessionMetricDto::from(out.item);
            if args.json {
                println!("{}", serde_json::to_string_pretty(&dto).unwrap_or_default());
            } else {
                println!("metric recorded: {}", dto.id);
            }
        }
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}
