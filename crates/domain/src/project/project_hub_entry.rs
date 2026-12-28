//! Enriched project row for the scalable projects hub.

use super::Project;
use super::detected_stack::DetectedStack;
use super::project_git_policy::ProjectGitPolicy;
use super::project_hub_entry_parts::ProjectHubEntryParts;
use super::project_hub_operational_counts::ProjectHubOperationalCounts;
use super::project_setup_label::ProjectSetupLabel;
use super::workspace_layout::WorkspaceLayout;
use crate::board::CardStage;
use crate::doctor::ProjectDoctorSummary;
use crate::git::GitWorkspaceInspection;

/// Registered project plus live workspace/git/doctor metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectHubEntry {
    project: Project,
    git: GitWorkspaceInspection,
    layout: WorkspaceLayout,
    git_policy: Option<ProjectGitPolicy>,
    configured_base_branch: Option<String>,
    hub_label: ProjectSetupLabel,
    doctor: ProjectDoctorSummary,
    counts: ProjectHubOperationalCounts,
    stacks: Vec<DetectedStack>,
    cards_by_stage: Vec<(CardStage, u32)>,
    last_activity_label: Option<String>,
}

impl ProjectHubEntry {
    /// Assembles a hub entry from grouped parts.
    #[must_use]
    pub fn assemble(parts: ProjectHubEntryParts) -> Self {
        Self {
            project: parts.project,
            git: parts.git,
            layout: parts.layout,
            git_policy: parts.git_policy,
            configured_base_branch: parts.configured_base_branch,
            hub_label: parts.hub_label,
            doctor: parts.doctor,
            counts: parts.counts,
            stacks: parts.stacks,
            cards_by_stage: parts.cards_by_stage,
            last_activity_label: parts.last_activity_label,
        }
    }

    /// Registry project aggregate.
    #[must_use]
    pub fn project(&self) -> &Project {
        &self.project
    }

    /// Git inspection snapshot.
    #[must_use]
    pub fn git(&self) -> &GitWorkspaceInspection {
        &self.git
    }

    /// Code Studio layout / spec-kit snapshot.
    #[must_use]
    pub fn layout(&self) -> &WorkspaceLayout {
        &self.layout
    }

    /// Parsed git policy when `project.toml` is valid.
    #[must_use]
    pub fn git_policy(&self) -> Option<&ProjectGitPolicy> {
        self.git_policy.as_ref()
    }

    /// Effective configured base branch (policy override or suggestion).
    #[must_use]
    pub fn configured_base_branch(&self) -> Option<&str> {
        self.configured_base_branch.as_deref()
    }

    /// Monochrome Code Studio pill label.
    #[must_use]
    pub const fn hub_label(&self) -> ProjectSetupLabel {
        self.hub_label
    }

    /// Doctor rollup for the card.
    #[must_use]
    pub fn doctor(&self) -> &ProjectDoctorSummary {
        &self.doctor
    }

    /// Operational counters.
    #[must_use]
    pub const fn counts(&self) -> ProjectHubOperationalCounts {
        self.counts
    }

    /// What it is written with.
    #[must_use]
    pub fn stacks(&self) -> &[DetectedStack] {
        &self.stacks
    }

    /// Cards of each stage that has any, in order. The delivered ones are not here.
    #[must_use]
    pub fn cards_by_stage(&self) -> &[(CardStage, u32)] {
        &self.cards_by_stage
    }

    /// Human-relative activity hint (pre-formatted by the edge).
    #[must_use]
    pub fn last_activity_label(&self) -> Option<&str> {
        self.last_activity_label.as_deref()
    }

    /// Whether doctor reports blocking issues.
    #[must_use]
    pub fn needs_attention(&self) -> bool {
        matches!(
            self.doctor.level(),
            crate::doctor::ProjectDoctorLevel::Error | crate::doctor::ProjectDoctorLevel::Warning
        ) || !self.layout.initialized()
    }
}
