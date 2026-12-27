use application::agent::use_cases::list_installed_agents::{
    ListInstalledAgentsHandler, ListInstalledAgentsQuery,
};
use bootstrap::Runtime;
use contracts::agent::InstalledAgentsSnapshotDto;

use crate::texts::fail;

/// Runs `cs agents detect`.
pub async fn run(runtime: &Runtime, json: bool) {
    let handler = ListInstalledAgentsHandler::new(runtime.agent_store());
    let out = handler.handle(ListInstalledAgentsQuery).await.unwrap_or_else(|err| fail(err));
    let dto = InstalledAgentsSnapshotDto::from(out.snapshot);
    if json {
        println!("{}", serde_json::to_string_pretty(&dto).unwrap_or_default());
    } else {
        crate::commands::agents_rescan::print_human(&dto);
    }
}
