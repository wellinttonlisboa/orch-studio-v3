//! [`UpdateProjectGitPolicyHandler`].

use orch_domain::ProjectId;

use super::output::UpdateProjectGitPolicyOutput;
use super::query::UpdateProjectGitPolicyQuery;
use crate::project::ports::{OrchProjectGitPolicyWriter, ProjectRepository};
use crate::shared::ports::PortError;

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
