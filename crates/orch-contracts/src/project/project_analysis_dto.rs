//! [`ProjectAnalysisDto`].

use orch_application::project::use_cases::analyze_project::AnalyzeProjectOutput;
use orch_domain::ProjectAnalysis;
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
    /// `.orch-v3` directory present.
    pub has_orch_v3: bool,
    /// `AGENTS.md` present.
    pub has_agents_md: bool,
    /// Detected technology stacks.
    pub detected_stacks: Vec<DetectedStackDto>,
    /// Installed agent count on host.
    pub detected_agents_count: u32,
}

impl From<ProjectAnalysis> for ProjectAnalysisDto {
    fn from(value: ProjectAnalysis) -> Self {
        Self {
            root_path: value.root_path().to_owned(),
            directory_exists: value.directory_exists(),
            is_git_repo: value.is_git_repo(),
            git_branch: value.git_branch().map(str::to_owned),
            has_orch_v3: value.has_orch_v3(),
            has_agents_md: value.has_agents_md(),
            detected_stacks: value.detected_stacks().iter().cloned().map(Into::into).collect(),
            detected_agents_count: value.detected_agents_count(),
        }
    }
}

impl From<AnalyzeProjectOutput> for ProjectAnalysisDto {
    fn from(value: AnalyzeProjectOutput) -> Self {
        value.analysis.into()
    }
}
