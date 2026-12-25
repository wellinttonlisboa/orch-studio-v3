//! Lightweight project doctor summary for the projects hub.

use orch_domain::{DoctorCheck, Project, ProjectDoctorSummary};

use crate::doctor::use_cases::project_doctor_checks::{
    ProjectDoctorSnapshots, collect_project_doctor_checks,
};
use crate::git::ports::GitWorkspaceInspector;
use crate::project::ports::{OrchProjectConfigReader, WorkspaceInspector};
use crate::shared::ports::PortError;

/// Builds hub card doctor rollups without global environment probes.
pub struct ProjectHubDoctorRollup<'a> {
    inspector: &'a dyn WorkspaceInspector,
    config_reader: &'a dyn OrchProjectConfigReader,
}

impl<'a> ProjectHubDoctorRollup<'a> {
    /// Creates the rollup helper.
    #[must_use]
    pub const fn new(
        inspector: &'a dyn WorkspaceInspector,
        config_reader: &'a dyn OrchProjectConfigReader,
    ) -> Self {
        Self { inspector, config_reader }
    }

    /// Summarizes project checks using preloaded git and config snapshots.
    pub async fn summarize(
        &self,
        project: &Project,
        snapshots: ProjectDoctorSnapshots,
    ) -> Result<ProjectDoctorSummary, PortError> {
        let checks = self.collect(project, snapshots).await?;
        Ok(summary_from_checks(&checks))
    }

    async fn collect(
        &self,
        project: &Project,
        snapshots: ProjectDoctorSnapshots,
    ) -> Result<Vec<DoctorCheck>, PortError> {
        collect_project_doctor_checks(
            self.inspector,
            None::<&dyn GitWorkspaceInspector>,
            Some(self.config_reader),
            project,
            Some(snapshots),
        )
        .await
    }
}

fn summary_from_checks(checks: &[DoctorCheck]) -> ProjectDoctorSummary {
    let mut pass = 0_u32;
    let mut warn = 0_u32;
    let mut fail = 0_u32;
    for check in checks {
        match check.severity() {
            orch_domain::CheckSeverity::Pass => pass = pass.saturating_add(1),
            orch_domain::CheckSeverity::Warn => warn = warn.saturating_add(1),
            orch_domain::CheckSeverity::Fail => fail = fail.saturating_add(1),
        }
    }
    ProjectDoctorSummary::from_counts(pass, warn, fail)
}
