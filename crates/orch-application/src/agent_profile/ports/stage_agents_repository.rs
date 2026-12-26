//! [`StageAgentsRepository`].

use async_trait::async_trait;
use orch_domain::{ProjectId, StageAgents};

use crate::shared::ports::PortError;

/// Keeps the agents picked for the stages of a project or, without one, of every project.
#[async_trait]
pub trait StageAgentsRepository: Send + Sync {
    /// Loads the picks, empty when nobody picked anything.
    async fn load(&self, project_id: Option<&ProjectId>) -> Result<StageAgents, PortError>;

    /// Replaces the picks.
    async fn save(
        &self,
        project_id: Option<&ProjectId>,
        agents: &StageAgents,
    ) -> Result<(), PortError>;
}
