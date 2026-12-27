//! Runs that ended.

use async_trait::async_trait;
use domain::{AgentRunId, AgentRunOwner, AgentRunRecord, ProjectId};

use crate::agent_run::AgentRunSummary;
use crate::shared::ports::PortError;

/// Keeps the last runs of each card and of each conversation.
#[async_trait]
pub trait AgentRunHistory: Send + Sync {
    /// Adds a run, and forgets the oldest ones of its owner.
    async fn save(&self, project_id: &ProjectId, record: &AgentRunRecord) -> Result<(), PortError>;

    /// One run with all that it did.
    async fn find(
        &self,
        project_id: &ProjectId,
        run_id: &AgentRunId,
    ) -> Result<Option<AgentRunRecord>, PortError>;

    /// Runs of a card or of a conversation, newest first.
    async fn list(
        &self,
        project_id: &ProjectId,
        owner: &AgentRunOwner,
    ) -> Result<Vec<AgentRunSummary>, PortError>;

    /// Removes every run of an owner that is gone.
    async fn forget(&self, project_id: &ProjectId, owner: &AgentRunOwner) -> Result<(), PortError>;
}
