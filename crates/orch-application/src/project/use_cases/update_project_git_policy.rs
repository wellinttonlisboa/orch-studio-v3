//! Update `.orch-v3/project.toml` git policy.

use crate::project::ports::{OrchProjectGitPolicyWriter, ProjectRepository};
use crate::shared::ports::PortError;
use orch_domain::{Project, ProjectGitPolicy, ProjectId, UpdateProjectGitPolicy};

/// Updates git policy for one registered project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateProjectGitPolicyQuery {
    project_id: String,
    update: UpdateProjectGitPolicy,
}

impl UpdateProjectGitPolicyQuery {
    /// Query parts.
    #[must_use]
    pub const fn new(project_id: String, update: UpdateProjectGitPolicy) -> Self {
        Self { project_id, update }
    }

    /// Registry id.
    #[must_use]
    pub fn project_id(&self) -> &str {
        &self.project_id
    }

    /// Validated update.
    #[must_use]
    pub const fn update(&self) -> &UpdateProjectGitPolicy {
        &self.update
    }
}

/// Result of persisting git policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateProjectGitPolicyOutput {
    project: Project,
    policy: ProjectGitPolicy,
}

impl UpdateProjectGitPolicyOutput {
    /// Output parts.
    #[must_use]
    pub const fn new(project: Project, policy: ProjectGitPolicy) -> Self {
        Self { project, policy }
    }

    /// Registered project.
    #[must_use]
    pub const fn project(&self) -> &Project {
        &self.project
    }

    /// Stored policy.
    #[must_use]
    pub const fn policy(&self) -> &ProjectGitPolicy {
        &self.policy
    }
}

/// Persists git policy for a registered project.
pub struct UpdateProjectGitPolicyHandler<'a> {
    projects: &'a dyn ProjectRepository,
    writer: &'a dyn OrchProjectGitPolicyWriter,
}

impl<'a> UpdateProjectGitPolicyHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        writer: &'a dyn OrchProjectGitPolicyWriter,
    ) -> Self {
        Self { projects, writer }
    }

    /// Executes the update.
    pub async fn handle(
        &self,
        query: UpdateProjectGitPolicyQuery,
    ) -> Result<UpdateProjectGitPolicyOutput, PortError> {
        let id =
            ProjectId::new(query.project_id()).map_err(|e| PortError::Validation(e.to_string()))?;
        let Some(project) = self.projects.find_by_id(&id).await? else {
            return Err(PortError::NotFound(id.as_str().to_owned()));
        };
        let policy = query.update().policy().clone();
        self.writer.write_git_policy(project.path(), &policy).await?;
        Ok(UpdateProjectGitPolicyOutput::new(project, policy))
    }
}
