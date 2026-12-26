//! Injected ports for [`super::handler::ExportSupportBundleHandler`].

use std::path::PathBuf;

use crate::agent::ports::{AgentRegistry, InstalledAgentsStore};
use crate::agent_profile::ports::AgentProfileRepository;
use crate::doctor::ports::EnvironmentProbe;
use crate::git::ports::GitWorkspaceInspector;
use crate::journal::ports::JournalEntryRepository;
use crate::project::ports::{OrchProjectConfigReader, ProjectRepository, WorkspaceInspector};
use crate::shared::ports::Clock;
use crate::vault::ports::SecretMetadataRepository;
use crate::worktree::ports::WorktreeMetadataRepository;

/// Dependencies required to export a support bundle.
pub struct ExportSupportBundleDeps<'a> {
    /// Orch config root for disk usage scan.
    pub config_dir: PathBuf,
    pub environment: &'a dyn EnvironmentProbe,
    pub agents: &'a dyn AgentRegistry,
    pub agent_store: &'a dyn InstalledAgentsStore,
    pub agent_profiles: &'a dyn AgentProfileRepository,
    pub projects: &'a dyn ProjectRepository,
    pub worktrees: &'a dyn WorktreeMetadataRepository,
    pub journal: &'a dyn JournalEntryRepository,
    pub secret_metadata: &'a dyn SecretMetadataRepository,
    pub inspector: &'a dyn WorkspaceInspector,
    pub git_inspector: &'a dyn GitWorkspaceInspector,
    pub project_config: &'a dyn OrchProjectConfigReader,
    pub clock: &'a dyn Clock,
}
