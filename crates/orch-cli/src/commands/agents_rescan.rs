use orch_application::agent::use_cases::rescan_installed_agents::{
    RescanInstalledAgentsHandler, RescanInstalledAgentsQuery,
};
use orch_bootstrap::build_runtime;
use orch_contracts::agent::InstalledAgentsSnapshotDto;

/// Runs `orch agents rescan`.
pub async fn run(json: bool) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let runtime = build_runtime().await?;
    let handler = RescanInstalledAgentsHandler::new(runtime.agent_store());
    let out = handler.handle(RescanInstalledAgentsQuery).await?;
    let dto = InstalledAgentsSnapshotDto::from(out.snapshot);
    if json {
        println!("{}", serde_json::to_string_pretty(&dto)?);
    } else {
        print_human(&dto);
    }
    Ok(())
}

/// Human-readable detection summary.
pub fn print_human(snapshot: &InstalledAgentsSnapshotDto) {
    println!("Detected at: {}", snapshot.detected_at);
    for agent in &snapshot.agents {
        let status = if agent.installed { "installed" } else { "missing" };
        println!(
            "- {} ({}) [{}] source={}",
            agent.display_name, agent.kind, status, agent.capability_profile.source
        );
        if let Some(path) = &agent.executable_path {
            println!("    path: {path}");
        }
        if let Some(version) = &agent.version {
            println!("    version: {version}");
        }
    }
}
