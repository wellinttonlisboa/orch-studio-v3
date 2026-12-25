//! [`OrchProjectConfigReader`] reads `.orch-v3/project.toml`.

use async_trait::async_trait;
use orch_domain::{OrchWorkspaceLayout, ProjectGitPolicy, ProjectPath};

use crate::shared::ports::PortError;

/// Parsed orch project configuration and layout markers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrchProjectConfigSnapshot {
    layout: OrchWorkspaceLayout,
    git_policy: Option<ProjectGitPolicy>,
}

impl OrchProjectConfigSnapshot {
    /// Snapshot parts.
    #[must_use]
    pub const fn new(layout: OrchWorkspaceLayout, git_policy: Option<ProjectGitPolicy>) -> Self {
        Self { layout, git_policy }
    }

    /// Layout markers and constitution resolution.
    #[must_use]
    pub const fn layout(&self) -> &OrchWorkspaceLayout {
        &self.layout
    }

    /// Git policy when `project.toml` includes a valid `[git]` section.
    #[must_use]
    pub fn git_policy(&self) -> Option<&ProjectGitPolicy> {
        self.git_policy.as_ref()
    }
}

/// Reads orch v3 project files from disk.
#[async_trait]
pub trait OrchProjectConfigReader: Send + Sync {
    /// Loads config and layout flags for `root`.
    async fn read(&self, root: &ProjectPath) -> Result<OrchProjectConfigSnapshot, PortError>;

    /// Counts secrets under `.orch-v3/vault/` when present.
    async fn vault_secret_count(&self, root: &ProjectPath) -> Result<u32, PortError>;

    /// Whether `.orch-v3/mcp/servers.json` is absent or valid JSON.
    async fn mcp_config_valid(&self, root: &ProjectPath) -> Result<bool, PortError>;
}
