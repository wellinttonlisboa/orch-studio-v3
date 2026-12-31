//! Ports that [`super::use_cases::provision_card_worktree::ProvisionCardWorktreeHandler`] needs.

use crate::activity::ports::ActivitySink;
use crate::board::ports::BoardRepository;
use crate::git::ports::GitWorkspaceInspector;
use crate::project::ports::{ProjectConfigReader, ProjectRepository};
use crate::worktree::ports::{
    CardWorktreeClone, CardWorktreeGit, CardWorktreeGitSync, CardWorktreeSpecRepository,
    WorktreeMetadataRepository, WorktreeSettingsRepository,
};

/// Outbound ports of worktree provision.
#[derive(Clone, Copy)]
pub struct ProvisionCardWorktreeDeps<'a> {
    /// Projects.
    pub projects: &'a dyn ProjectRepository,
    /// Boards.
    pub boards: &'a dyn BoardRepository,
    /// Project config.
    pub config: &'a dyn ProjectConfigReader,
    /// Specs.
    pub specs: &'a dyn CardWorktreeSpecRepository,
    /// Git inspection.
    pub git_inspector: &'a dyn GitWorkspaceInspector,
    /// Worktree metadata.
    pub worktrees: &'a dyn WorktreeMetadataRepository,
    /// Git worktrees.
    pub git: &'a dyn CardWorktreeGit,
    /// Git sync.
    pub git_sync: &'a dyn CardWorktreeGitSync,
    /// Settings.
    pub settings: &'a dyn WorktreeSettingsRepository,
    /// Copy-on-write clone.
    pub clone: &'a dyn CardWorktreeClone,
    /// Activity bus.
    pub activity: &'a dyn ActivitySink,
}
