//! Lists registered projects enriched for the projects hub UI.

use crate::agent::ports::InstalledAgentsStore;
use crate::agent_run::ports::AgentRunRegistry;
use crate::board::ports::BoardRepository;
use crate::doctor::ports::EnvironmentProbe;
use crate::doctor::use_cases::check_computer::check_computer;
use crate::doctor::use_cases::check_project::check_project;
use crate::doctor::use_cases::project_facts::ProjectFactsReader;
use crate::git::ports::GitWorkspaceInspector;
use crate::project::ports::{ProjectConfigReader, ProjectRepository, WorkspaceInspector};
use crate::shared::ports::PortError;
use crate::vault::ports::SecretMetadataRepository;
use crate::vault::use_cases::{CountVaultSecretsForHubHandler, CountVaultSecretsForHubQuery};
use domain::{
    AgentRunStatus, Board, CardStage, DoctorCheck, Project, ProjectDoctorSummary, ProjectHubEntry,
    ProjectHubEntryParts, ProjectHubOperationalCounts, ProjectSetupLabel,
};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

/// Loads hub entries for all registered projects.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ListProjectsHubQuery;

/// Enriched project rows for the hub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListProjectsHubOutput {
    /// Hub entries in repository order.
    pub entries: Vec<ProjectHubEntry>,
}

/// Cloneable port bundle for bounded parallel hub row assembly.
#[derive(Clone)]
pub struct ListProjectsHubSharedDependencies {
    /// Project registry.
    pub projects: Arc<dyn ProjectRepository>,
    /// Git inspector.
    pub git_inspector: Arc<dyn GitWorkspaceInspector>,
    /// Code Studio config reader.
    pub config_reader: Arc<dyn ProjectConfigReader>,
    /// Board loader.
    pub boards: Arc<dyn BoardRepository>,
    /// Agent run registry.
    pub agent_runs: Arc<dyn AgentRunRegistry>,
    /// Workspace inspector for doctor rollup.
    pub workspace_inspector: Arc<dyn WorkspaceInspector>,
    /// Checks of this computer, that count in every project.
    pub environment: Arc<dyn EnvironmentProbe>,
    /// Agents of this computer.
    pub agents: Arc<dyn InstalledAgentsStore>,
    /// Vault metadata for hub secret counts.
    pub vault_metadata: Arc<dyn SecretMetadataRepository>,
}

const HUB_PROJECT_PARALLELISM: usize = 8;

/// Builds enriched hub rows for all registered projects.
pub struct ListProjectsHubHandler {
    deps: ListProjectsHubSharedDependencies,
}

impl ListProjectsHubHandler {
    /// Creates the handler.
    #[must_use]
    pub const fn new(deps: ListProjectsHubSharedDependencies) -> Self {
        Self { deps }
    }

    /// Executes the hub listing query.
    pub async fn handle(
        &self,
        _query: ListProjectsHubQuery,
    ) -> Result<ListProjectsHubOutput, PortError> {
        let mut projects = self.deps.projects.list().await?;
        projects.retain(|own| !own.catalog().is_archived());
        if projects.is_empty() {
            return Ok(ListProjectsHubOutput { entries: Vec::new() });
        }

        let agents = self.deps.agents.list_installed().await?;
        let computer = Arc::new(check_computer(self.deps.environment.as_ref(), &agents).await?);
        let semaphore = Arc::new(Semaphore::new(HUB_PROJECT_PARALLELISM));
        let mut join_set = JoinSet::new();

        for project in projects {
            let deps = self.deps.clone();
            let computer = Arc::clone(&computer);
            let semaphore = Arc::clone(&semaphore);
            join_set.spawn(async move {
                let _permit = semaphore
                    .acquire_owned()
                    .await
                    .map_err(|e| PortError::Io(format!("hub semaphore closed: {e}")))?;
                build_hub_entry(deps, project, &computer).await
            });
        }

        let mut entries = Vec::with_capacity(join_set.len());
        while let Some(joined) = join_set.join_next().await {
            let row = joined.map_err(|e| PortError::Io(format!("hub task join: {e}")))??;
            entries.push(row);
        }

        entries.sort_by(|left, right| {
            left.project().display_name().as_str().cmp(right.project().display_name().as_str())
        });

        Ok(ListProjectsHubOutput { entries })
    }
}

async fn build_hub_entry(
    deps: ListProjectsHubSharedDependencies,
    project: Project,
    computer: &[DoctorCheck],
) -> Result<ProjectHubEntry, PortError> {
    let path = project.path().clone();
    let reader = ProjectFactsReader {
        inspector: deps.workspace_inspector.as_ref(),
        git_inspector: deps.git_inspector.as_ref(),
        config_reader: deps.config_reader.as_ref(),
    };
    let facts = reader.read(&project).await?;
    let checks = [computer, &check_project(&project, &facts)?].concat();
    let doctor = ProjectDoctorSummary::from_checks(&checks);
    let (git, config) = (facts.git, facts.config);
    let layout = config.layout().clone();
    let git_policy = git.has_git().then(|| config.git_policy(&git)).transpose()?;
    let configured_base_branch =
        git_policy.as_ref().map(|policy| policy.default_base_branch().to_owned());

    let board = deps.boards.load(project.id()).await?;
    let cards_by_stage = cards_by_stage(&board);
    let active_cards = cards_by_stage.iter().map(|(_, count)| count).sum();
    let stacks = deps.workspace_inspector.detect_stacks(path.as_str()).await?;

    let vault_secret_count = CountVaultSecretsForHubHandler::new(deps.vault_metadata.as_ref())
        .handle(CountVaultSecretsForHubQuery { project_id: project.id().clone() })
        .await?
        .project_secret_count;

    let runs = deps.agent_runs.list_for_project(project.id()).await?;
    let active_agent_sessions =
        u32::try_from(runs.iter().filter(|run| run.status() == AgentRunStatus::Running).count())
            .unwrap_or(0);

    let hub_label = ProjectSetupLabel::resolve(layout.initialized(), layout.spec_kit().detected());

    let counts =
        ProjectHubOperationalCounts::new(active_cards, vault_secret_count, active_agent_sessions);

    let last_activity_label = project.catalog().last_opened_at().map(str::to_owned);

    Ok(ProjectHubEntry::assemble(ProjectHubEntryParts {
        project,
        git,
        layout,
        git_policy,
        configured_base_branch,
        hub_label,
        doctor,
        counts,
        stacks,
        cards_by_stage,
        last_activity_label,
    }))
}

fn cards_by_stage(board: &Board) -> Vec<(CardStage, u32)> {
    let mut counts = BTreeMap::new();
    for card in board.cards().iter().filter(|card| card.stage() != CardStage::Done) {
        *counts.entry(card.stage()).or_default() += 1;
    }
    counts.into_iter().collect()
}
