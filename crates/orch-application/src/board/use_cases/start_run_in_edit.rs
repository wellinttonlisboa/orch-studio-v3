//! Starts an agent run as part of a board edit.

use orch_domain::{AgentRunSnapshot, AgentTask, Card, CardId, CardPhase, ProjectId};

use crate::board::ports::{AgentRunExecutor, AgentRunRegistry, BoardEdit};
use crate::shared::ports::PortError;

/// Code of a run refused because the card already has one.
const ALREADY_RUNNING: &str = "agent.already_running";

/// Refuses a second run of the same card. Call it while holding the board edit, or two requests
/// may both find the card free.
pub(super) async fn ensure_no_active_run(
    runs: &dyn AgentRunRegistry,
    project_id: &ProjectId,
    card_id: &CardId,
    title: &str,
) -> Result<(), PortError> {
    if runs.active_for_card(project_id, card_id).await?.is_some() {
        return Err(PortError::Refused { code: ALREADY_RUNNING, subject: title.to_owned() });
    }
    Ok(())
}

/// Starts the run and only then stores the board, so a run that does not start changes nothing.
/// The outcome of a run that ends at once waits for this edit.
pub(super) async fn start_run_in_edit(
    edit: Box<dyn BoardEdit>,
    executor: &dyn AgentRunExecutor,
    project_id: &ProjectId,
    card: &Card,
    phase: CardPhase,
    working_directory: &str,
    task: AgentTask,
) -> Result<AgentRunSnapshot, PortError> {
    let snapshot = executor.start(project_id, card, phase, working_directory, task).await?;
    if let Err(error) = edit.save().await {
        let _ = executor.stop(snapshot.id()).await;
        return Err(error);
    }
    Ok(snapshot)
}
