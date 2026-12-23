use orch_application::agent::use_cases::sync_agent_rules::{
    SyncAgentRulesHandler, SyncAgentRulesQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::agent::RuleSyncReportDto;

/// Runs `orch agents sync-rules`.
pub async fn run(project_id: String, agent_kind: Option<String>, json: bool) -> Result<(), String> {
    let runtime = OrchRuntime::bootstrap().await.map_err(|e| format!("bootstrap failed: {e}"))?;
    let handler = SyncAgentRulesHandler::new(
        runtime.projects(),
        runtime.agents(),
        runtime.agent_store(),
        runtime.canonical_rules(),
    );
    let out = handler
        .handle(SyncAgentRulesQuery { project_id, agent_kind })
        .await
        .map_err(|e| e.to_string())?;
    let dto = RuleSyncReportDto::from(out.report);
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&dto).map_err(|e| format!("json encode failed: {e}"))?
        );
    } else {
        print_human(&dto);
    }
    Ok(())
}

fn print_human(report: &RuleSyncReportDto) {
    println!("Rule sync for project {}", report.project_id);
    for entry in &report.entries {
        println!("  {}:", entry.kind);
        for file in &entry.written {
            println!("    wrote {}", file.relative_path);
        }
        for file in &entry.unchanged {
            println!("    unchanged {}", file.relative_path);
        }
        for err in &entry.errors {
            println!("    error: {err}");
        }
    }
}
