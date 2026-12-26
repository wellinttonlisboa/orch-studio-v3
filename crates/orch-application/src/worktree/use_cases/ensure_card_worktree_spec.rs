//! Ensure lazy worktree spec.

use crate::board::ports::BoardRepository;
use crate::git::ports::GitWorkspaceInspector;
use crate::project::ports::{OrchProjectConfigReader, ProjectRepository};
use crate::shared::ports::PortError;
use crate::worktree::ports::CardWorktreeSpecRepository;
use orch_domain::{
    CardId, CardWorktreeSpec, GitBranchName, LazyCardWorktreeSpecInput, ProjectGitPolicy,
    ProjectId, ProjectPath, fallback_project_git_policy, format_card_branch_name,
    resolve_card_base_branch,
};

/// Ensures a lazy worktree spec exists for a card.
pub struct EnsureCardWorktreeSpecQuery {
    /// Project identifier.
    pub project_id: String,
    /// Board card identifier.
    pub card_id: String,
    /// Optional per-card base branch override.
    pub base_branch_override: Option<String>,
    /// Optional reason for a base-branch override.
    pub override_reason: Option<String>,
}

/// Lazy spec result.
pub struct EnsureCardWorktreeSpecOutput {
    /// Spec.
    pub spec: CardWorktreeSpec,
}

/// Ensures a lazy worktree spec exists for a card.
pub struct EnsureCardWorktreeSpecHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    config: &'a dyn OrchProjectConfigReader,
    specs: &'a dyn CardWorktreeSpecRepository,
    git_inspector: &'a dyn GitWorkspaceInspector,
}

impl<'a> EnsureCardWorktreeSpecHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        boards: &'a dyn BoardRepository,
        config: &'a dyn OrchProjectConfigReader,
        specs: &'a dyn CardWorktreeSpecRepository,
        git_inspector: &'a dyn GitWorkspaceInspector,
    ) -> Self {
        Self { projects, boards, config, specs, git_inspector }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: EnsureCardWorktreeSpecQuery,
    ) -> Result<EnsureCardWorktreeSpecOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".into()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        let card =
            board.card(&card_id).ok_or_else(|| PortError::Validation("card not found".into()))?;
        if self.specs.find_by_card(&project_id, &card_id).await?.is_some() {
            let existing = self
                .specs
                .find_by_card(&project_id, &card_id)
                .await?
                .ok_or_else(|| PortError::Repository("spec disappeared".into()))?;
            return Ok(EnsureCardWorktreeSpecOutput { spec: existing });
        }
        let root = ProjectPath::new(project.path().as_str())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let snapshot = self.config.read(&root).await?;
        let fallback_policy;
        let policy: &ProjectGitPolicy = if let Some(configured) = snapshot.git_policy() {
            configured
        } else {
            let inspection = self.git_inspector.inspect(&root).await?;
            fallback_policy = fallback_project_git_policy(&inspection)
                .map_err(|e| PortError::Validation(e.to_string()))?;
            &fallback_policy
        };
        let explicit = match query.base_branch_override {
            Some(branch) => {
                Some(GitBranchName::new(branch).map_err(|e| PortError::Validation(e.to_string()))?)
            }
            None => None,
        };
        let (base_branch, from_policy) =
            resolve_card_base_branch(policy, card.card_type(), explicit.as_ref())
                .map_err(|e| PortError::Validation(e.to_string()))?;
        let branch_name =
            format_card_branch_name(policy, card.card_type(), card.id(), card.title())
                .map_err(|e| PortError::Validation(e.to_string()))?;
        let worktree_path = format!(".orch-v3/worktrees/{}", card_id.as_str());
        let spec = LazyCardWorktreeSpecInput {
            card_id,
            base_remote: policy.default_remote().to_owned(),
            base_branch,
            branch_name,
            worktree_relative_path: worktree_path,
            base_from_policy: from_policy,
            override_reason: query.override_reason,
        }
        .into_spec()
        .map_err(|e| PortError::Validation(e.to_string()))?;
        self.specs.save(&project_id, &spec).await?;
        Ok(EnsureCardWorktreeSpecOutput { spec })
    }
}
