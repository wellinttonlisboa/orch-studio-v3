//! [`SqlitePlanReminderRepository`].

use application::agent_run::ports::PlanReminderRepository;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{AgentRunId, AgentRunOwner, PlanReminder, ProjectId};
use serde::{Deserialize, Serialize};

use crate::shared::database::{Database, Records};

#[derive(Serialize, Deserialize)]
struct StoredPlanReminder {
    owner: String,
    run_id: String,
    back_at_unix_ms: u64,
}

/// Reminders by project and owner.
pub struct SqlitePlanReminderRepository {
    reminders: Records<StoredPlanReminder>,
}

impl SqlitePlanReminderRepository {
    /// Works on the database of this machine.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { reminders: Records::new(database, "plan_reminder") }
    }
}

#[async_trait]
impl PlanReminderRepository for SqlitePlanReminderRepository {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<PlanReminder>, PortError> {
        let stored = self.reminders.all(project_id.as_str()).await?;
        let read = |own: StoredPlanReminder| {
            Some(PlanReminder {
                owner: AgentRunOwner::from_key(&own.owner)?,
                run_id: AgentRunId::new(own.run_id).ok()?,
                back_at_unix_ms: own.back_at_unix_ms,
            })
        };
        Ok(stored.into_iter().filter_map(read).collect())
    }

    async fn save(&self, project_id: &ProjectId, reminder: &PlanReminder) -> Result<(), PortError> {
        let owner = reminder.owner.key();
        let stored = StoredPlanReminder {
            owner: owner.clone(),
            run_id: reminder.run_id.as_str().to_owned(),
            back_at_unix_ms: reminder.back_at_unix_ms,
        };
        self.reminders.save(project_id.as_str(), &owner, &stored).await
    }

    async fn forget(&self, project_id: &ProjectId, owner: &AgentRunOwner) -> Result<(), PortError> {
        self.reminders.delete(project_id.as_str(), &owner.key()).await.map(drop)
    }
}
