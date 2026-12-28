//! Runs, to read again.

use async_trait::async_trait;
use domain::{AgentRunId, AgentRunOwner, AgentRunRecord, ProjectId};

use crate::agent_run::AgentRunSummary;
use crate::shared::ports::PortError;

/// Keeps the last runs of each card and of each conversation.
#[async_trait]
pub trait AgentRunHistory: Send + Sync {
    /// Writes a run as it is now, and forgets the oldest ones of its owner. One that did not end is
    /// only given back when it ends, or when the app that ran it is gone: then it failed.
    async fn save(&self, project_id: &ProjectId, record: &AgentRunRecord) -> Result<(), PortError>;

    /// One run that ended, with all that it did.
    async fn find(
        &self,
        project_id: &ProjectId,
        run_id: &AgentRunId,
    ) -> Result<Option<AgentRunRecord>, PortError>;

    /// Runs of a card or of a conversation that ended, newest first.
    async fn list(
        &self,
        project_id: &ProjectId,
        owner: &AgentRunOwner,
    ) -> Result<Vec<AgentRunSummary>, PortError>;

    /// Runs that ended at a moment or later, in every project, the last one to end first.
    async fn ended_since(
        &self,
        unix_ms: u64,
    ) -> Result<Vec<(ProjectId, AgentRunSummary)>, PortError>;

    /// The last run that ended of each card, in each stage, newest first.
    async fn last_of_cards(
        &self,
        project_id: &ProjectId,
    ) -> Result<Vec<AgentRunSummary>, PortError>;

    /// Removes every run of an owner that is gone.
    async fn forget(&self, project_id: &ProjectId, owner: &AgentRunOwner) -> Result<(), PortError>;
}
