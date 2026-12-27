//! [`ProjectAnalysis`] read-only workspace inspection.

use super::detected_stack::DetectedStack;

/// Snapshot of an on-disk workspace before registration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectAnalysis {
    root_path: String,
    directory_exists: bool,
    is_git_repo: bool,
    git_branch: Option<String>,
    has_project_folder: bool,
    has_agents_md: bool,
    detected_stacks: Vec<DetectedStack>,
    detected_agents_count: u32,
}

impl ProjectAnalysis {
    /// Full analysis snapshot.
    #[must_use]
    #[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools)]
    pub fn new(
        root_path: impl Into<String>,
        directory_exists: bool,
        is_git_repo: bool,
        git_branch: Option<String>,
        has_project_folder: bool,
        has_agents_md: bool,
        detected_stacks: Vec<DetectedStack>,
        detected_agents_count: u32,
    ) -> Self {
        Self {
            root_path: root_path.into(),
            directory_exists,
            is_git_repo,
            git_branch,
            has_project_folder,
            has_agents_md,
            detected_stacks,
            detected_agents_count,
        }
    }

    /// Absolute or relative workspace root.
    #[must_use]
    pub fn root_path(&self) -> &str {
        &self.root_path
    }

    /// Whether the directory exists.
    #[must_use]
    pub const fn directory_exists(&self) -> bool {
        self.directory_exists
    }

    /// `.git` present.
    #[must_use]
    pub const fn is_git_repo(&self) -> bool {
        self.is_git_repo
    }

    /// Current branch when in a git repo.
    #[must_use]
    pub fn git_branch(&self) -> Option<&str> {
        self.git_branch.as_deref()
    }

    /// `.code` directory present.
    #[must_use]
    pub const fn has_project_folder(&self) -> bool {
        self.has_project_folder
    }

    /// `AGENTS.md` at repo root.
    #[must_use]
    pub const fn has_agents_md(&self) -> bool {
        self.has_agents_md
    }

    /// Inferred technology stacks.
    #[must_use]
    pub fn detected_stacks(&self) -> &[DetectedStack] {
        &self.detected_stacks
    }

    /// Count of installed coding agents on the host.
    #[must_use]
    pub const fn detected_agents_count(&self) -> u32 {
        self.detected_agents_count
    }
}
