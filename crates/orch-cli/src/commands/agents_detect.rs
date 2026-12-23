use orch_application::agent::use_cases::list_installed_agents::{
    ListInstalledAgentsHandler, ListInstalledAgentsQuery,
};
use orch_bootstrap::build_runtime;
use orch_contracts::agent::InstalledAgentsSnapshotDto;

/// Runs `orch agents detect`.
pub async fn run(json: bool) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let runtime = build_runtime().await?;
    let handler = ListInstalledAgentsHandler::new(runtime.agent_store());
    let out = handler.handle(ListInstalledAgentsQuery).await?;
    let dto = InstalledAgentsSnapshotDto::from(out.snapshot);
    if json {
        println!("{}", serde_json::to_string_pretty(&dto)?);
    } else {
        crate::commands::agents_rescan::print_human(&dto);
    }
    Ok(())
}
