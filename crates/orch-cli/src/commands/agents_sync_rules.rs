use orch_application::agent::use_cases::sync_agent_rules::{
    SyncAgentRulesHandler, SyncAgentRulesQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::agent::RuleSyncReportDto;

use crate::texts::{fail, text};

/// Runs `orch agents sync-rules`.
pub async fn run(
    runtime: &OrchRuntime,
    project_id: String,
    agent_kind: Option<String>,
    json: bool,
) {
    let handler = SyncAgentRulesHandler::new(
        runtime.projects(),
        runtime.agents(),
        runtime.agent_store(),
        runtime.canonical_rules(),
    );
    let out = handler
        .handle(SyncAgentRulesQuery { project_id, agent_kind })
        .await
        .unwrap_or_else(|err| fail(err));
    let dto = RuleSyncReportDto::from(out.report);
    if json {
        println!("{}", serde_json::to_string_pretty(&dto).unwrap_or_default());
    } else {
        print_human(&dto);
    }
}

fn print_human(report: &RuleSyncReportDto) {
    println!("{}", text("rules.title", &report.project_id));
    for entry in &report.entries {
        println!("  {}:", entry.kind);
        for file in &entry.written {
            println!("    {}", text("rules.written", &file.relative_path));
        }
        for file in &entry.unchanged {
            println!("    {}", text("rules.unchanged", &file.relative_path));
        }
        for err in &entry.errors {
            println!("    {}", text("rules.failed", err));
        }
    }
}
