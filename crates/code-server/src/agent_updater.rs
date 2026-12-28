//! Runs the updates of the agent CLIs that a person asked for, while the app is open.

use std::sync::Arc;
use std::time::Duration;

use application::agent_update::use_cases::RunAgentUpdatesHandler;
use bootstrap::Runtime;
use tracing::warn;

/// Whoever clicks sees it begin.
const PAUSE: Duration = Duration::from_secs(1);

/// Never ends. One that waits for an agent to finish is looked at again each time.
pub async fn keep(runtime: Arc<Runtime>) {
    loop {
        if let Err(error) = RunAgentUpdatesHandler::new(runtime.agent_updates()).handle().await {
            warn!(%error, "the updates of the agent CLIs did not go on");
        }
        tokio::time::sleep(PAUSE).await;
    }
}
