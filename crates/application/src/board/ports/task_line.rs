//! [`TaskLine`] outbound port.

use domain::{AgentRunId, CardId, ProjectId};

/// The run that does the next tasks of a card, and who does the ones after them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TasksInLine {
    /// The run.
    pub run: AgentRunId,
    /// Ids of the tasks that it has to finish.
    pub tasks: Vec<String>,
    /// Agent that the person chose, when it is not the one of the stage.
    pub profile_slug: Option<String>,
    /// CLI that the person chose, when it is not the one of the agent.
    pub provider_slug: Option<String>,
}

/// Remembers the cards whose tasks go one after the other. It is forgotten when the app closes:
/// nothing begins without somebody there.
pub trait TaskLine: Send + Sync {
    /// Keeps what a card does now, in the place of what it did before.
    fn put(&self, project_id: &ProjectId, card_id: &CardId, line: TasksInLine);

    /// Takes it out, so that a run is followed only once.
    fn take(&self, project_id: &ProjectId, card_id: &CardId) -> Option<TasksInLine>;
}
