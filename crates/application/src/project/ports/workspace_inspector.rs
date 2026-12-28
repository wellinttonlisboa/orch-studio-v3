//! [`WorkspaceInspector`] read-only workspace analysis.

use async_trait::async_trait;
use domain::{DetectedStack, ProjectAnalysis};

use crate::shared::ports::PortError;

/// Inspects an on-disk workspace directory.
#[async_trait]
pub trait WorkspaceInspector: Send + Sync {
    /// Builds a [`ProjectAnalysis`] for the given root path string.
    async fn analyze(&self, root_path: &str) -> Result<ProjectAnalysis, PortError>;

    /// What the project is written with, by the files at its root.
    async fn detect_stacks(&self, root_path: &str) -> Result<Vec<DetectedStack>, PortError>;

    /// Whether new files can be created under the workspace root.
    async fn is_writable(&self, root_path: &str) -> Result<bool, PortError>;
}
