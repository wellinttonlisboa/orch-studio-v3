//! [`FindProjectFilesHandler`].

use domain::{ProjectFileEntry, ProjectId};

use crate::project::ports::ProjectRepository;
use crate::project_files::ports::ProjectFileFinder;
use crate::shared::ports::PortError;

/// What fits in a menu.
const MOST: usize = 20;

/// Finds files of a project by pieces of their paths.
pub struct FindProjectFilesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    finder: &'a dyn ProjectFileFinder,
}

impl<'a> FindProjectFilesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        finder: &'a dyn ProjectFileFinder,
    ) -> Self {
        Self { projects, finder }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        project_id: String,
        words: &str,
    ) -> Result<Vec<ProjectFileEntry>, PortError> {
        let id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let project = self.projects.find_by_id(&id).await?;
        let project = project.ok_or_else(|| PortError::missing("project.not_found", ""))?;
        self.finder.find(project.path(), words, MOST).await
    }
}
