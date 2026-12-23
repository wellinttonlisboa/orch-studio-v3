//! [`GetBoardHandler`].

use orch_domain::ProjectId;

use super::output::GetBoardOutput;
use super::query::GetBoardQuery;
use crate::board::ports::BoardRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// Loads the board for a registered project.
pub struct GetBoardHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
}

impl<'a> GetBoardHandler<'a> {
    #[must_use]
    pub const fn new(projects: &'a dyn ProjectRepository, boards: &'a dyn BoardRepository) -> Self {
        Self { projects, boards }
    }

    pub async fn handle(&self, query: GetBoardQuery) -> Result<GetBoardOutput, PortError> {
        let id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&id).await?.is_none() {
            return Err(PortError::Validation("project not found".to_owned()));
        }
        let board = self.boards.load(&id).await?;
        Ok(GetBoardOutput { board })
    }
}
