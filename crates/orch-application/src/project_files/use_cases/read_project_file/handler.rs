//! [`ReadProjectFileHandler`].

use super::output::ReadProjectFileOutput;
use super::query::ReadProjectFileQuery;
use crate::project::ports::ProjectRepository;
use crate::project_files::ports::ProjectFileReader;
use crate::shared::ports::PortError;
use orch_domain::ProjectId;

/// Reads a bounded preview for a project-relative file.
pub struct ReadProjectFileHandler<'a> {
    projects: &'a dyn ProjectRepository,
    reader: &'a dyn ProjectFileReader,
}

impl<'a> ReadProjectFileHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        reader: &'a dyn ProjectFileReader,
    ) -> Self {
        Self { projects, reader }
    }

    /// Returns preview metadata for `relative_path`.
    pub async fn handle(
        &self,
        query: ReadProjectFileQuery,
    ) -> Result<ReadProjectFileOutput, PortError> {
        let id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
        let relative_path = query.relative_path.trim().replace('\\', "/");
        if relative_path.is_empty() || relative_path.contains("..") {
            return Err(PortError::Validation("invalid relative path".to_owned()));
        }
        let preview = self.reader.read_preview(project.path(), &relative_path).await?;
        Ok(ReadProjectFileOutput { preview })
    }
}
