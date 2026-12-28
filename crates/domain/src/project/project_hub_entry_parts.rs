//! Assembly parts for [`super::ProjectHubEntry`].

use super::Project;
use super::detected_stack::DetectedStack;
use super::project_git_policy::ProjectGitPolicy;
use super::project_hub_operational_counts::ProjectHubOperationalCounts;
use super::project_setup_label::ProjectSetupLabel;
use super::workspace_layout::WorkspaceLayout;
use crate::board::CardStage;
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
    /// What it is written with.
    pub stacks: Vec<DetectedStack>,
    /// Cards of each stage that has any, in order. The delivered ones are not here.
    pub cards_by_stage: Vec<(CardStage, u32)>,
    /// Activity hint.
    pub last_activity_label: Option<String>,
}
