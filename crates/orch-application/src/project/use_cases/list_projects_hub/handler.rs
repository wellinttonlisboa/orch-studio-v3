//! [`ListProjectsHubHandler`].

use orch_domain::{
    AgentRunStatus, CardStatus, OrchHubLabel, ProjectDoctorSummary, ProjectHubEntry,
    ProjectHubEntryParts, ProjectHubOperationalCounts,
};

use super::dependencies::ListProjectsHubDependencies;
use super::output::ListProjectsHubOutput;
use super::query::ListProjectsHubQuery;
use crate::doctor::use_cases::run_doctor::{RunDoctorHandler, RunDoctorQuery};
use crate::shared::ports::PortError;

/// Builds enriched hub rows for all registered projects.
pub struct ListProjectsHubHandler<'a> {
    deps: ListProjectsHubDependencies<'a>,
}

impl<'a> ListProjectsHubHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(deps: ListProjectsHubDependencies<'a>) -> Self {
        Self { deps }
    }

    /// Executes the hub listing query.
    pub async fn handle(
        &self,
        _query: ListProjectsHubQuery,
    ) -> Result<ListProjectsHubOutput, PortError> {
        let projects = self.deps.projects.list().await?;
        let mut entries = Vec::with_capacity(projects.len());

        for project in projects {
            let path = project.path().clone();
            let git = self.deps.git_inspector.inspect(&path).await?;
            let config = self.deps.config_reader.read(&path).await?;
            let layout = config.layout().clone();
            let git_policy = config.git_policy().cloned();

            let configured_base_branch = resolve_base_branch(&git, git_policy.as_ref());

            let board = self.deps.boards.load(project.id()).await?;
            let active_cards =
                board.cards().iter().filter(|card| card.status() != CardStatus::Done).count()
                    as u32;

            let vault_secret_count = self.deps.config_reader.vault_secret_count(&path).await?;

            let doctor_handler = RunDoctorHandler::new(
                self.deps.environment,
                self.deps.agents,
                self.deps.clock,
                Some(self.deps.projects),
                self.deps.workspace_inspector,
                Some(self.deps.git_inspector),
                Some(self.deps.config_reader),
            );
            let doctor_out = doctor_handler
                .handle(RunDoctorQuery { project_id: Some(project.id().as_str().to_owned()) })
                .await?;
            let report = &doctor_out.report;
            let doctor = ProjectDoctorSummary::from_counts(
                report.pass_count(),
                report.warn_count(),
                report.fail_count(),
            );

            let runs = self.deps.agent_runs.list_for_project(project.id()).await?;
            let active_agent_sessions = u32::try_from(
                runs.iter().filter(|run| run.status() == AgentRunStatus::Running).count(),
            )
            .unwrap_or(0);

            let hub_label =
                OrchHubLabel::resolve(layout.orch_initialized(), layout.spec_kit().detected());

            let counts = ProjectHubOperationalCounts::new(
                active_cards,
                vault_secret_count,
                active_agent_sessions,
            );

            let last_activity_label = project.catalog().last_opened_at().map(str::to_owned);

            entries.push(ProjectHubEntry::assemble(ProjectHubEntryParts {
                project,
                git,
                layout,
                git_policy,
                configured_base_branch,
                hub_label,
                doctor,
                counts,
                last_activity_label,
            }));
        }

        Ok(ListProjectsHubOutput { entries })
    }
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
