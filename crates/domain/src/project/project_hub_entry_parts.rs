//! Assembly parts for [`super::ProjectHubEntry`].

use super::Project;
use super::project_git_policy::ProjectGitPolicy;
use super::project_hub_operational_counts::ProjectHubOperationalCounts;
use super::project_setup_label::ProjectSetupLabel;
use super::workspace_layout::WorkspaceLayout;
use crate::doctor::ProjectDoctorSummary;
use crate::git::GitWorkspaceInspection;

/// Fields required to build a hub entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectHubEntryParts {
    /// Registry project.
    pub project: Project,
    /// Git snapshot.
    pub git: GitWorkspaceInspection,
    /// Layout markers.
    pub layout: WorkspaceLayout,
    /// Parsed git policy.
    pub git_policy: Option<ProjectGitPolicy>,
    /// Effective base branch label.
    pub configured_base_branch: Option<String>,
    /// Code Studio pill label.
    pub hub_label: ProjectSetupLabel,
    /// Doctor rollup.
    pub doctor: ProjectDoctorSummary,
    /// Counters.
    pub counts: ProjectHubOperationalCounts,
    /// Activity hint.
    pub last_activity_label: Option<String>,
}
