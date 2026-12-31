//! [`WorkspaceCatalog`].

use async_trait::async_trait;
use domain::{Workspace, WorkspaceId};

use crate::shared::ports::PortError;

/// Workspaces stored on this machine.
#[async_trait]
pub trait WorkspaceCatalog: Send + Sync {
    /// Every workspace.
    async fn list(&self) -> Result<Vec<Workspace>, PortError>;

    /// One workspace.
    async fn find(&self, id: &WorkspaceId) -> Result<Option<Workspace>, PortError>;

    /// Inserts or replaces a workspace.
    async fn save(&self, workspace: &Workspace) -> Result<(), PortError>;

    /// Removes a workspace.
    async fn remove(&self, id: &WorkspaceId) -> Result<(), PortError>;
}
