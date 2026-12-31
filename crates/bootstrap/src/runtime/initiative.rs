//! Workspaces and initiatives.

use std::sync::Arc;

use application::activity::ports::ActivitySink;
use application::initiative::InitiativeStudio;
use application::initiative::ports::{
    ChangesetHost, ContractChecker, ContractPlanner, ContractStore, InitiativeRepository,
    InitiativeWork,
};
use application::workspace::ports::WorkspaceCatalog;
use infrastructure::initiative::{
    CliContractPlanner, FsContractStore, LocalChangesetHost, SchemaContractChecker,
    SqliteInitiativeRepository, StudioInitiativeWork,
};
use infrastructure::workspace::FileWorkspaceCatalog;

use super::Runtime;
use super::activity::ActivityPorts;
use super::agent_runs::AgentRunPorts;
use super::agents::AgentPorts;
use super::board::BoardPorts;
use super::foundation::Foundation;
use super::issue::IssuePorts;
use super::project::ProjectPorts;
use super::worktree::WorktreePorts;

/// Workspace and initiative adapters.
pub(super) struct InitiativePorts {
    pub(super) workspaces: Arc<dyn WorkspaceCatalog>,
    pub(super) studio: InitiativeStudio,
}

/// Ports an initiative draws from, grouped so wiring stays one argument.
pub(super) struct InitiativeWire<'a> {
    pub(super) base: &'a Foundation,
    pub(super) project: &'a ProjectPorts,
    pub(super) board: &'a BoardPorts,
    pub(super) worktree: &'a WorktreePorts,
    pub(super) agent_runs: &'a AgentRunPorts,
    pub(super) agents: &'a AgentPorts,
    pub(super) issue: &'a IssuePorts,
    pub(super) activity: &'a ActivityPorts,
}

impl InitiativePorts {
    pub(super) fn wire(ports: InitiativeWire<'_>) -> Self {
        let workspaces: Arc<dyn WorkspaceCatalog> =
            Arc::new(FileWorkspaceCatalog::new(&ports.base.config_dir));
        let initiatives: Arc<dyn InitiativeRepository> =
            Arc::new(SqliteInitiativeRepository::new(ports.base.database.clone()));
        let contracts: Arc<dyn ContractStore> =
            Arc::new(FsContractStore::new(&ports.base.config_dir));
        let planner: Arc<dyn ContractPlanner> =
            Arc::new(CliContractPlanner::new(Arc::clone(&contracts)));
        let checker: Arc<dyn ContractChecker> = Arc::new(SchemaContractChecker);
        let work: Arc<dyn InitiativeWork> = Arc::new(StudioInitiativeWork {
            projects: Arc::clone(&ports.project.projects),
            boards: Arc::clone(&ports.board.boards),
            clock: Arc::clone(&ports.base.clock),
            config: Arc::clone(&ports.project.project_config_reader),
            git_inspector: Arc::clone(&ports.project.git_workspace_inspector),
            specs: Arc::clone(&ports.worktree.worktree_specs),
            worktrees: Arc::clone(&ports.worktree.worktrees),
            git: Arc::clone(&ports.worktree.worktree_git),
            git_sync: Arc::clone(&ports.worktree.worktree_git_sync),
            settings: Arc::clone(&ports.worktree.worktree_settings),
            clone: Arc::clone(&ports.worktree.worktree_clone),
            activity: Arc::clone(&ports.activity.sink) as Arc<dyn ActivitySink>,
            executor: Arc::clone(&ports.agent_runs.executor),
            runs: Arc::clone(&ports.agents.agent_run_registry),
            card_issues: Arc::clone(&ports.issue.card_issues),
        });
        let changeset: Arc<dyn ChangesetHost> =
            Arc::new(LocalChangesetHost::new(&ports.base.config_dir));
        let activity: Arc<dyn ActivitySink> =
            Arc::clone(&ports.activity.sink) as Arc<dyn ActivitySink>;
        Self {
            workspaces: Arc::clone(&workspaces),
            studio: InitiativeStudio {
                initiatives,
                workspaces,
                contracts,
                planner,
                checker,
                work,
                changeset,
                activity,
                clock: Arc::clone(&ports.base.clock),
            },
        }
    }
}

impl Runtime {
    /// Workspaces that group projects.
    #[must_use]
    pub fn workspaces(&self) -> &dyn WorkspaceCatalog {
        self.initiative.workspaces.as_ref()
    }

    /// Shared workspace catalog.
    #[must_use]
    pub fn workspaces_arc(&self) -> Arc<dyn WorkspaceCatalog> {
        Arc::clone(&self.initiative.workspaces)
    }

    /// Initiative studio of ports.
    #[must_use]
    pub fn initiative_studio(&self) -> &InitiativeStudio {
        &self.initiative.studio
    }
}
