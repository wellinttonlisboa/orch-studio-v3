//! [`PlanReminderRepository`].

use async_trait::async_trait;
use domain::{AgentRunOwner, PlanReminder, ProjectId};

use crate::shared::ports::PortError;

/// Who wants to know when a plan is back.
#[async_trait]
pub trait PlanReminderRepository: Send + Sync {
    /// Reminders of a project.
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<PlanReminder>, PortError>;

    /// Keeps a reminder, in place of the one that its owner had.
    async fn save(&self, project_id: &ProjectId, reminder: &PlanReminder) -> Result<(), PortError>;

    /// Forgets the reminder of an owner.
    async fn forget(&self, project_id: &ProjectId, owner: &AgentRunOwner) -> Result<(), PortError>;
}
