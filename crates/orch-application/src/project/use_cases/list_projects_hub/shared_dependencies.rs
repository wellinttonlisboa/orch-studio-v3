//! Arc-backed ports for parallel hub listing.

use std::sync::Arc;

use crate::board::ports::{AgentRunRegistry, BoardRepository};
use crate::git::ports::GitWorkspaceInspector;
use crate::project::ports::{OrchProjectConfigReader, ProjectRepository, WorkspaceInspector};
use crate::vault::ports::SecretMetadataRepository;

/// Cloneable port bundle for bounded parallel hub row assembly.
#[derive(Clone)]
pub struct ListProjectsHubSharedDependencies {
    /// Project registry.
    pub projects: Arc<dyn ProjectRepository>,
    /// Git inspector.
    pub git_inspector: Arc<dyn GitWorkspaceInspector>,
    /// Orch config reader.
    pub config_reader: Arc<dyn OrchProjectConfigReader>,
    /// Board loader.
    pub boards: Arc<dyn BoardRepository>,
    /// Agent run registry.
    pub agent_runs: Arc<dyn AgentRunRegistry>,
    /// Workspace inspector for doctor rollup.
    pub workspace_inspector: Arc<dyn WorkspaceInspector>,
    /// Vault metadata for hub secret counts.
    pub vault_metadata: Arc<dyn SecretMetadataRepository>,
}
