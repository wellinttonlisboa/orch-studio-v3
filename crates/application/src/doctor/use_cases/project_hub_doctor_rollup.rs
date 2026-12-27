//! Hub doctor rollup without global probes.

use crate::doctor::use_cases::project_doctor_checks::{
    ProjectDoctorSnapshots, collect_project_doctor_checks,
};
use crate::git::ports::GitWorkspaceInspector;
use crate::project::ports::{ProjectConfigReader, WorkspaceInspector};
use crate::shared::ports::PortError;
use domain::{DoctorCheck, Project, ProjectDoctorSummary};

/// Builds hub card doctor rollups without global environment probes.
pub struct ProjectHubDoctorRollup<'a> {
    inspector: &'a dyn WorkspaceInspector,
    config_reader: &'a dyn ProjectConfigReader,
}

impl<'a> ProjectHubDoctorRollup<'a> {
    /// Creates the rollup helper.
    #[must_use]
    pub const fn new(
        inspector: &'a dyn WorkspaceInspector,
        config_reader: &'a dyn ProjectConfigReader,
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
            domain::CheckSeverity::Pass => pass = pass.saturating_add(1),
            domain::CheckSeverity::Warn => warn = warn.saturating_add(1),
            domain::CheckSeverity::Fail => fail = fail.saturating_add(1),
        }
    }
    ProjectDoctorSummary::from_counts(pass, warn, fail)
}
