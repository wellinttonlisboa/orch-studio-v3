//! Run doctor use case.

use crate::agent::ports::AgentRegistry;
use crate::doctor::ports::EnvironmentProbe;
use crate::doctor::use_cases::project_doctor_checks::collect_project_doctor_checks;
use crate::git::ports::GitWorkspaceInspector;
use crate::project::ports::{OrchProjectConfigReader, ProjectRepository, WorkspaceInspector};
use crate::shared::ports::{Clock, PortError};
use orch_domain::{
    CheckCategory, CheckId, CheckSeverity, DetectedAgent, DoctorCheck, DoctorReport, ProjectId,
};

/// Requests a global or project-scoped doctor run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunDoctorQuery {
    /// When set, run project-scoped checks for this registered id.
    pub project_id: Option<String>,
}

/// Doctor run result.
#[derive(Debug, Clone, PartialEq, Eq)]
/// Result payload.
pub struct RunDoctorOutput {
    /// Complete diagnostic report.
    pub report: DoctorReport,
}

/// Runs global and optional project doctor checks.
pub struct RunDoctorHandler<'a> {
    environment: &'a dyn EnvironmentProbe,
    agents: &'a dyn AgentRegistry,
    clock: &'a dyn Clock,
    projects: Option<&'a dyn ProjectRepository>,
    inspector: &'a dyn WorkspaceInspector,
    git_inspector: Option<&'a dyn GitWorkspaceInspector>,
    project_config: Option<&'a dyn OrchProjectConfigReader>,
}

impl<'a> RunDoctorHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        environment: &'a dyn EnvironmentProbe,
        agents: &'a dyn AgentRegistry,
        clock: &'a dyn Clock,
        projects: Option<&'a dyn ProjectRepository>,
        inspector: &'a dyn WorkspaceInspector,
        git_inspector: Option<&'a dyn GitWorkspaceInspector>,
        project_config: Option<&'a dyn OrchProjectConfigReader>,
    ) -> Self {
        Self { environment, agents, clock, projects, inspector, git_inspector, project_config }
    }

    /// Executes doctor checks.
    pub async fn handle(&self, query: RunDoctorQuery) -> Result<RunDoctorOutput, PortError> {
        let mut checks = Vec::new();
        checks.extend(self.run_global_checks().await?);

        if let Some(raw_id) = query.project_id {
            let id = ProjectId::new(raw_id).map_err(|e| PortError::Validation(e.to_string()))?;
            checks.extend(self.run_project_checks(&id).await?);
            let report = DoctorReport::from_checks(Some(id), checks, self.clock.unix_millis());
            return Ok(RunDoctorOutput { report });
        }

        let report = DoctorReport::from_checks(None, checks, self.clock.unix_millis());
        Ok(RunDoctorOutput { report })
    }

    async fn run_global_checks(&self) -> Result<Vec<DoctorCheck>, PortError> {
        let mut checks = Vec::new();

        let git = self.environment.probe_git().await?;
        checks.push(if git.available {
            check(
                "git_cli",
                CheckCategory::Toolchain,
                CheckSeverity::Pass,
                "doctor.git_cli.title",
                git.executable_path,
                None,
                None,
            )?
        } else {
            check(
                "git_cli",
                CheckCategory::Toolchain,
                CheckSeverity::Fail,
                "doctor.git_cli.title",
                None,
                None,
                Some("doctor.git_cli.remediation"),
            )?
        });

        let temp_ok = self.environment.probe_temp_writable().await?;
        checks.push(if temp_ok {
            check(
                "workspace_writable",
                CheckCategory::Environment,
                CheckSeverity::Pass,
                "doctor.workspace_writable.title",
                None,
                None,
                None,
            )?
        } else {
            check(
                "workspace_writable",
                CheckCategory::Environment,
                CheckSeverity::Fail,
                "doctor.workspace_writable.title",
                Some("temp directory not writable".to_owned()),
                None,
                Some("doctor.workspace_writable.remediation"),
            )?
        });

        for provider in self.agents.providers() {
            let detected = provider.detect().await?;
            let slug = detected.kind().slug().as_str();
            let check_id = format!("agent_{slug}");
            if detected.installed() {
                checks.push(check(
                    &check_id,
                    CheckCategory::Agents,
                    CheckSeverity::Pass,
                    "doctor.agent_installed.title",
                    Some(detected.kind().label().to_owned()),
                    agent_installed_subtitle(&detected),
                    None,
                )?);
            } else {
                checks.push(check(
                    &check_id,
                    CheckCategory::Agents,
                    CheckSeverity::Warn,
                    "doctor.agent_missing.title",
                    Some(detected.kind().label().to_owned()),
                    None,
                    Some("doctor.agent_missing.remediation"),
                )?);
            }
        }

        Ok(checks)
    }

    async fn run_project_checks(&self, id: &ProjectId) -> Result<Vec<DoctorCheck>, PortError> {
        let Some(repo) = self.projects else {
            return Err(PortError::Validation("project repository not configured".to_owned()));
        };

        let Some(project) = repo.find_by_id(id).await? else {
            let check = check(
                "project_registered",
                CheckCategory::Workspace,
                CheckSeverity::Fail,
                "doctor.project_registered.title",
                Some(id.as_str().to_owned()),
                None,
                Some("doctor.project_registered.remediation"),
            )?;
            return Ok(vec![check]);
        };

        collect_project_doctor_checks(
            self.inspector,
            self.git_inspector,
            self.project_config,
            &project,
            None,
        )
        .await
    }
}

fn agent_installed_subtitle(detected: &DetectedAgent) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(version) = detected.version_label() {
        parts.push(version.to_owned());
    }
    if let Some(path) = detected.executable_path() {
        parts.push(path.to_owned());
    }
    if parts.is_empty() { None } else { Some(parts.join(" · ")) }
}

fn check(
    id: &str,
    category: CheckCategory,
    severity: CheckSeverity,
    title_key: &str,
    detail: Option<String>,
    subtitle: Option<String>,
    remediation_key: Option<&str>,
) -> Result<DoctorCheck, PortError> {
    let check_id = CheckId::new(id).map_err(|e| PortError::Validation(e.to_string()))?;
    Ok(DoctorCheck::new(
        check_id,
        category,
        severity,
        title_key,
        detail,
        subtitle,
        remediation_key.map(str::to_owned),
    ))
}

#[cfg(test)]
#[path = "run_doctor_test.rs"]
mod handler_test;
