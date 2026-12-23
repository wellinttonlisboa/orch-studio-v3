//! [`WorkspaceInspector`] read-only workspace analysis.

use async_trait::async_trait;
use orch_domain::ProjectAnalysis;

use crate::shared::ports::PortError;

/// Inspects an on-disk workspace directory.
#[async_trait]
pub trait WorkspaceInspector: Send + Sync {
    /// Builds a [`ProjectAnalysis`] for the given root path string.
    async fn analyze(&self, root_path: &str) -> Result<ProjectAnalysis, PortError>;

    /// Whether new files can be created under the workspace root.
    async fn is_writable(&self, root_path: &str) -> Result<bool, PortError>;
}
