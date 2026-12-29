//! [`ProjectRepairer`] outbound port.

use async_trait::async_trait;
use domain::ProjectPath;

use crate::shared::ports::PortError;

/// Writes one thing that a project misses. What exists stays as it is.
#[async_trait]
pub trait ProjectRepairer: Send + Sync {
    /// Writes a first `AGENTS.md`.
    async fn create_agent_rules(&self, root: &ProjectPath) -> Result<(), PortError>;

    /// Writes a first constitution.
    async fn create_constitution(&self, root: &ProjectPath) -> Result<(), PortError>;

    /// Begins a Git repository. Nothing is committed or sent.
    async fn create_repository(&self, root: &ProjectPath) -> Result<(), PortError>;
}
