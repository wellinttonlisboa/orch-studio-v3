//! [`AgentRunEnds`].

use async_trait::async_trait;
use domain::{AgentRunOwner, ProjectId};

/// Says when an owner has no agent anymore, for what waits for it.
#[async_trait]
pub trait AgentRunEnds: Send + Sync {
    /// An agent ended, or there is something new to do for an owner without one.
    fn tell(&self, project_id: &ProjectId, owner: &AgentRunOwner);

    /// Waits for the next one. Each is heard once.
    async fn next(&self) -> (ProjectId, AgentRunOwner);
}
