//! Injected ports for [`super::ListProjectsHubHandler`].

use crate::agent::ports::AgentRegistry;
use crate::board::ports::{AgentRunRegistry, BoardRepository};
use crate::doctor::ports::EnvironmentProbe;
use crate::git::ports::GitWorkspaceInspector;
use crate::project::ports::{OrchProjectConfigReader, ProjectRepository, WorkspaceInspector};
use crate::shared::ports::Clock;

/// Port bundle for hub listing.
pub struct ListProjectsHubDependencies<'a> {
    /// Project registry.
    pub projects: &'a dyn ProjectRepository,
    /// Git inspector.
    pub git_inspector: &'a dyn GitWorkspaceInspector,
    /// Orch config reader.
    pub config_reader: &'a dyn OrchProjectConfigReader,
    /// Board loader.
    pub boards: &'a dyn BoardRepository,
    /// Agent run registry.
    pub agent_runs: &'a dyn AgentRunRegistry,
    /// Environment probe.
    pub environment: &'a dyn EnvironmentProbe,
    /// Agent registry.
    pub agents: &'a dyn AgentRegistry,
    /// Workspace inspector.
    pub workspace_inspector: &'a dyn WorkspaceInspector,
    /// Clock.
    pub clock: &'a dyn Clock,
}
