//! [`FindProjectFilesHandler`].

use domain::{AgentSessionId, ProjectFileEntry, ProjectId, ProjectPath};

use crate::agent_session::ports::AgentSessionRepository;
use crate::project::ports::ProjectRepository;
use crate::project_files::ports::ProjectFileFinder;
use crate::shared::ports::PortError;

/// What fits in a menu.
const MOST: usize = 20;

/// Asks for the files with these words in their paths.
pub struct FindProjectFilesQuery {
    /// Registered project id.
    pub project_id: String,
    /// A conversation, to look where it works.
    pub session_id: Option<String>,
    /// Pieces of a path.
    pub words: String,
}

/// Finds files of a project by pieces of their paths.
pub struct FindProjectFilesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
    finder: &'a dyn ProjectFileFinder,
}

impl<'a> FindProjectFilesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
        finder: &'a dyn ProjectFileFinder,
    ) -> Self {
        Self { projects, sessions, finder }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: FindProjectFilesQuery,
    ) -> Result<Vec<ProjectFileEntry>, PortError> {
        let id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let project = self.projects.find_by_id(&id).await?;
        let project = project.ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let mut folder = project.path().clone();
        if let Some(session) = query.session_id {
            let session = AgentSessionId::new(session).map_err(PortError::rejected)?;
            // A conversation that did not begin yet works in the project.
            if let Some(session) = self.sessions.get(&id, &session).await? {
                folder = ProjectPath::new(session.working_folder(project.path()))
                    .map_err(PortError::rejected)?;
            }
        }
        self.finder.find(&folder, &query.words, MOST).await
    }
}
