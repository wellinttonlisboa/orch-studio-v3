//! [`ProjectConfigReader`] reads `.code/project.toml`.

use async_trait::async_trait;
use domain::{ProjectGitPolicy, ProjectPath, WorkspaceLayout};

use crate::shared::ports::PortError;

/// Parsed Code Studio project configuration and layout markers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectConfigSnapshot {
    layout: WorkspaceLayout,
    git_policy: Option<ProjectGitPolicy>,
}

impl ProjectConfigSnapshot {
    /// Snapshot parts.
    #[must_use]
    pub const fn new(layout: WorkspaceLayout, git_policy: Option<ProjectGitPolicy>) -> Self {
        Self { layout, git_policy }
    }

    /// Layout markers and constitution resolution.
    #[must_use]
    pub const fn layout(&self) -> &WorkspaceLayout {
        &self.layout
    }

    /// Git policy when `project.toml` includes a valid `[git]` section.
    #[must_use]
    pub fn git_policy(&self) -> Option<&ProjectGitPolicy> {
        self.git_policy.as_ref()
    }
}

/// Reads Code Studio project files from disk.
#[async_trait]
pub trait ProjectConfigReader: Send + Sync {
    /// Loads config and layout flags for `root`.
    async fn read(&self, root: &ProjectPath) -> Result<ProjectConfigSnapshot, PortError>;

    /// Counts secrets under `.code/vault/` when present.
    async fn vault_secret_count(&self, root: &ProjectPath) -> Result<u32, PortError>;

    /// Whether `.code/mcp/servers.json` is absent or valid JSON.
    async fn mcp_config_valid(&self, root: &ProjectPath) -> Result<bool, PortError>;
}
