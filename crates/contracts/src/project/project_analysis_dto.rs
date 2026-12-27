//! [`ProjectAnalysisDto`].

use application::project::use_cases::analyze_project::AnalyzeProjectOutput;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::detected_stack_dto::DetectedStackDto;

/// Project analysis on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectAnalysisDto {
    /// Workspace root path.
    pub root_path: String,
    /// Directory exists.
    pub directory_exists: bool,
    /// Git repository present.
    pub is_git_repo: bool,
    /// Current branch when applicable.
    pub git_branch: Option<String>,
    /// `.code` directory present.
    pub has_project_folder: bool,
    /// `AGENTS.md` present.
    pub has_agents_md: bool,
    /// Detected technology stacks.
    pub detected_stacks: Vec<DetectedStackDto>,
    /// Installed agent count on host.
    pub detected_agents_count: u32,
    /// Local git branches when `is_git_repo`.
    pub local_branches: Vec<String>,
    /// Remote git branches when `is_git_repo`.
    pub remote_branches: Vec<String>,
    /// Suggested default base branch when git metadata is available.
    pub suggested_default_base_branch: Option<String>,
}

impl From<AnalyzeProjectOutput> for ProjectAnalysisDto {
    fn from(value: AnalyzeProjectOutput) -> Self {
        let analysis = value.analysis;
        let (local_branches, remote_branches, suggested_default_base_branch) =
            value.git_branches.map_or((Vec::new(), Vec::new(), None), |catalog| {
                (
                    catalog.local_branches().to_vec(),
                    catalog.remote_branches().to_vec(),
                    catalog.suggested_default_base_branch().map(str::to_owned),
                )
            });
        Self {
            root_path: analysis.root_path().to_owned(),
            directory_exists: analysis.directory_exists(),
            is_git_repo: analysis.is_git_repo(),
            git_branch: analysis.git_branch().map(str::to_owned),
            has_project_folder: analysis.has_project_folder(),
            has_agents_md: analysis.has_agents_md(),
            detected_stacks: analysis.detected_stacks().iter().cloned().map(Into::into).collect(),
            detected_agents_count: analysis.detected_agents_count(),
            local_branches,
            remote_branches,
            suggested_default_base_branch,
        }
    }
}
