//! [`ProjectConfigReader`] reads `.code/project.toml`.

use async_trait::async_trait;
use domain::{
    GitChoices, GitWorkspaceInspection, ProjectGitPolicy, ProjectPath, WorkspaceLayout,
    resolve_git_policy,
};

use crate::shared::ports::PortError;

/// Parsed Code Studio project configuration and layout markers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectConfigSnapshot {
    layout: WorkspaceLayout,
    git: GitChoices,
    general_git: GitChoices,
}

impl ProjectConfigSnapshot {
    /// Snapshot parts.
    #[must_use]
    pub const fn new(layout: WorkspaceLayout, git: GitChoices, general_git: GitChoices) -> Self {
        Self { layout, git, general_git }
    }

    /// Layout markers and constitution resolution.
    #[must_use]
    pub const fn layout(&self) -> &WorkspaceLayout {
        &self.layout
    }

    /// What was chosen for the project itself.
    #[must_use]
    pub const fn git(&self) -> &GitChoices {
        &self.git
    }

    /// What rules in the project, with the general choices and what the repository shows.
    pub fn git_policy(
        &self,
        repository: &GitWorkspaceInspection,
    ) -> Result<ProjectGitPolicy, PortError> {
        resolve_git_policy(&self.git, &self.general_git, repository).map_err(PortError::rejected)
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
