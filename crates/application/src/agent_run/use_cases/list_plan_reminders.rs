//! Runs whose plan a person waits for.

use domain::{PlanReminder, ProjectId};

use crate::agent_run::ports::PlanReminderRepository;
use crate::shared::ports::PortError;

/// Lists the reminders of a project.
pub struct ListPlanRemindersHandler<'a> {
    reminders: &'a dyn PlanReminderRepository,
}

impl<'a> ListPlanRemindersHandler<'a> {
    #[must_use]
    pub const fn new(reminders: &'a dyn PlanReminderRepository) -> Self {
        Self { reminders }
    }

    pub async fn handle(&self, project_id: String) -> Result<Vec<PlanReminder>, PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        self.reminders.list(&project_id).await
    }
}
