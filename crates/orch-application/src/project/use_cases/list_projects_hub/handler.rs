//! [`ListProjectsHubHandler`].

use std::sync::Arc;

use orch_domain::{
    AgentRunStatus, CardStatus, OrchHubLabel, Project, ProjectHubEntry, ProjectHubEntryParts,
    ProjectHubOperationalCounts,
};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use super::dependencies::ListProjectsHubSharedDependencies;
use super::output::ListProjectsHubOutput;
use super::query::ListProjectsHubQuery;
use crate::doctor::use_cases::project_doctor_checks::ProjectDoctorSnapshots;
use crate::doctor::use_cases::project_hub_doctor_rollup::ProjectHubDoctorRollup;
use crate::shared::ports::PortError;
use crate::vault::use_cases::{CountVaultSecretsForHubHandler, CountVaultSecretsForHubQuery};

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
        let projects = self.deps.projects.list().await?;
        if projects.is_empty() {
            return Ok(ListProjectsHubOutput { entries: Vec::new() });
        }

        let semaphore = Arc::new(Semaphore::new(HUB_PROJECT_PARALLELISM));
        let mut join_set = JoinSet::new();

        for project in projects {
            let deps = self.deps.clone();
            let semaphore = Arc::clone(&semaphore);
            join_set.spawn(async move {
                let _permit = semaphore
                    .acquire_owned()
                    .await
                    .map_err(|e| PortError::Io(format!("hub semaphore closed: {e}")))?;
                build_hub_entry(deps, project).await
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
) -> Result<ProjectHubEntry, PortError> {
    let path = project.path().clone();
    let git = deps.git_inspector.inspect(&path).await?;
    let config = deps.config_reader.read(&path).await?;
    let layout = config.layout().clone();
    let git_policy = config.git_policy().cloned();

    let configured_base_branch = resolve_base_branch(&git, git_policy.as_ref());

    let board = deps.boards.load(project.id()).await?;
    let active_cards =
        board.cards().iter().filter(|card| card.status() != CardStatus::Done).count() as u32;

    let vault_secret_count = CountVaultSecretsForHubHandler::new(deps.vault_metadata.as_ref())
        .handle(CountVaultSecretsForHubQuery { project_id: project.id().clone() })
        .await?
        .project_secret_count;

    let doctor_rollup =
        ProjectHubDoctorRollup::new(deps.workspace_inspector.as_ref(), deps.config_reader.as_ref());
    let doctor = doctor_rollup
        .summarize(&project, ProjectDoctorSnapshots { git: git.clone(), config: config.clone() })
        .await?;

    let runs = deps.agent_runs.list_for_project(project.id()).await?;
    let active_agent_sessions =
        u32::try_from(runs.iter().filter(|run| run.status() == AgentRunStatus::Running).count())
            .unwrap_or(0);

    let hub_label = OrchHubLabel::resolve(layout.orch_initialized(), layout.spec_kit().detected());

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
        last_activity_label,
    }))
}

fn resolve_base_branch(
    git: &orch_domain::GitWorkspaceInspection,
    policy: Option<&orch_domain::ProjectGitPolicy>,
) -> Option<String> {
    if let Some(policy) = policy {
        return Some(policy.default_base_branch().to_owned());
    }
    git.suggested_default_base_branch().map(str::to_owned)
}
