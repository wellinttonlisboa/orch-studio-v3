//! [`GitWorkspaceInspector`] outbound port.

use async_trait::async_trait;
use orch_domain::{GitWorkspaceInspection, ProjectPath};

use crate::shared::ports::PortError;

/// Inspects on-disk git metadata for a workspace root.
#[async_trait]
pub trait GitWorkspaceInspector: Send + Sync {
    /// Builds a [`GitWorkspaceInspection`] for `root`.
    async fn inspect(&self, root: &ProjectPath) -> Result<GitWorkspaceInspection, PortError>;
}
