use orch_application::agent::use_cases::rescan_installed_agents::{
    RescanInstalledAgentsHandler, RescanInstalledAgentsQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::agent::InstalledAgentsSnapshotDto;

use crate::texts::{fail, text};

/// Runs `orch agents rescan`.
pub async fn run(runtime: &OrchRuntime, json: bool) {
    let handler = RescanInstalledAgentsHandler::new(runtime.agent_store());
    let out = handler.handle(RescanInstalledAgentsQuery).await.unwrap_or_else(|err| fail(err));
    let dto = InstalledAgentsSnapshotDto::from(out.snapshot);
    if json {
        println!("{}", serde_json::to_string_pretty(&dto).unwrap_or_default());
    } else {
        print_human(&dto);
    }
}

/// Human-readable detection summary.
pub fn print_human(snapshot: &InstalledAgentsSnapshotDto) {
    println!("{}", text("agents.detected_at", &snapshot.detected_at));
    for agent in &snapshot.agents {
        let status =
            if agent.installed { text("agents.installed", "") } else { text("agents.missing", "") };
        println!(
            "- {} ({}) [{}] {}",
            agent.display_name,
            agent.kind,
            status,
            text("agents.source", &agent.capability_profile.source)
        );
        if let Some(path) = &agent.executable_path {
            println!("    {}", text("agents.path", path));
        }
        if let Some(version) = &agent.version {
            println!("    {}", text("agents.version", version));
        }
    }
}
