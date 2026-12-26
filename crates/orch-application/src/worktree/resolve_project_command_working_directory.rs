//! Resolves the project root directory for project-scoped shell commands.

use orch_domain::ProjectId;

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// Absolute project workspace root for scheduled automations without a card context.
pub async fn resolve_project_command_working_directory(
    projects: &dyn ProjectRepository,
    project_id: &ProjectId,
) -> Result<String, PortError> {
    let project = projects
        .find_by_id(project_id)
        .await?
        .ok_or_else(|| PortError::Validation("project not found".into()))?;
    Ok(project.path().as_str().to_owned())
}
