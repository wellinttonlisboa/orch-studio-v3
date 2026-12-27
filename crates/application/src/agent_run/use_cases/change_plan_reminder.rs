//! Asks to be told when a plan is back, or not anymore.

use domain::{AgentRunId, PlanReminder, ProjectId};

use crate::agent_run::ports::{AgentRunHistory, PlanReminderRepository};
use crate::shared::ports::PortError;

/// Which run stopped, and whether the person wants to know.
pub struct ChangePlanReminderQuery {
    pub project_id: String,
    pub run_id: String,
    pub wanted: bool,
}

/// Keeps or forgets the reminder of a run that reached the limit of a plan.
pub struct ChangePlanReminderHandler<'a> {
    history: &'a dyn AgentRunHistory,
    reminders: &'a dyn PlanReminderRepository,
}

impl<'a> ChangePlanReminderHandler<'a> {
    #[must_use]
    pub const fn new(
        history: &'a dyn AgentRunHistory,
        reminders: &'a dyn PlanReminderRepository,
    ) -> Self {
        Self { history, reminders }
    }

    pub async fn handle(&self, query: ChangePlanReminderQuery) -> Result<(), PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let run_id = AgentRunId::new(query.run_id).map_err(PortError::rejected)?;
        let run = self.history.find(&project_id, &run_id).await?;
        let run = run.ok_or_else(|| PortError::missing("agent.run_not_found", ""))?;
        let owner = run.snapshot.owner().clone();
        if !query.wanted {
            return self.reminders.forget(&project_id, &owner).await;
        }
        let back_at_unix_ms = run
            .log
            .limit
            .and_then(|limit| limit.resets_at_unix_ms)
            .ok_or_else(|| PortError::invalid("agent_run.limit_without_time", ""))?;
        self.reminders.save(&project_id, &PlanReminder { owner, run_id, back_at_unix_ms }).await
    }
}
