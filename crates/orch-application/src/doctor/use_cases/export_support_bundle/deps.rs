//! Injected ports for [`super::handler::ExportSupportBundleHandler`].

use std::path::PathBuf;

use crate::agent::ports::{AgentRegistry, InstalledAgentsStore};
use crate::agent_profile::ports::AgentProfileRepository;
use crate::doctor::ports::{ConfigDiskUsagePort, EnvironmentProbe};
use crate::git::ports::GitWorkspaceInspector;
use crate::journal::ports::JournalEntryRepository;
use crate::project::ports::{OrchProjectConfigReader, ProjectRepository, WorkspaceInspector};
use crate::shared::ports::Clock;
use crate::vault::ports::VaultSecretRedactionSourcePort;
use crate::worktree::ports::WorktreeMetadataRepository;

/// Dependencies required to export a support bundle.
pub struct ExportSupportBundleDeps<'a> {
    /// Orch config root for disk usage scan.
    pub config_dir: PathBuf,
    /// Host OS and toolchain probes for doctor.
    pub environment: &'a dyn EnvironmentProbe,
    /// CLI agent registry.
    pub agents: &'a dyn AgentRegistry,
    /// Installed agent snapshot store.
    pub agent_store: &'a dyn InstalledAgentsStore,
    /// Saved agent profiles.
    pub agent_profiles: &'a dyn AgentProfileRepository,
    /// Workspace projects list.
    pub projects: &'a dyn ProjectRepository,
    /// Per-card worktree metadata.
    pub worktrees: &'a dyn WorktreeMetadataRepository,
    /// Activity and terminal journal.
    pub journal: &'a dyn JournalEntryRepository,
    /// Vault literals used for bundle redaction.
    pub vault_redaction: &'a dyn VaultSecretRedactionSourcePort,
    /// Config directory disk usage probe.
    pub config_disk_usage: &'a dyn ConfigDiskUsagePort,
    /// Generic workspace inspector for doctor.
    pub inspector: &'a dyn WorkspaceInspector,
    /// Git-specific workspace inspector.
    pub git_inspector: &'a dyn GitWorkspaceInspector,
    /// Orch project config reader.
    pub project_config: &'a dyn OrchProjectConfigReader,
    /// Wall-clock for timestamps.
    pub clock: &'a dyn Clock,
}
