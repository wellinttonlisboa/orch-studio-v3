//! The project of a conversation.

use domain::{AgentSession, ProjectPath};

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// Folder of the project that a conversation is about.
pub(super) async fn project_path_of(
    projects: &dyn ProjectRepository,
    session: &AgentSession,
) -> Result<ProjectPath, PortError> {
    let project = projects.find_by_id(session.project_id()).await?;
    let project = project.ok_or_else(|| PortError::missing("project.not_found", ""))?;
    Ok(project.path().clone())
}
