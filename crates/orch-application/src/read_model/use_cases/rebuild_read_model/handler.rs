//! [`RebuildReadModelHandler`].

use orch_domain::ProjectId;

use super::output::RebuildReadModelOutput;
use super::query::RebuildReadModelQuery;
use crate::project::ports::ProjectRepository;
use crate::read_model::ports::ReadModelIndex;
use crate::shared::ports::PortError;

/// Re-indexes registered projects into SQLite.
pub struct RebuildReadModelHandler<'a> {
    index: &'a dyn ReadModelIndex,
    projects: &'a dyn ProjectRepository,
}

impl<'a> RebuildReadModelHandler<'a> {
    /// Creates the handler.
    pub const fn new(index: &'a dyn ReadModelIndex, projects: &'a dyn ProjectRepository) -> Self {
        Self { index, projects }
    }

    /// Runs a full or single-project rebuild.
    pub async fn handle(
        &self,
        query: RebuildReadModelQuery,
    ) -> Result<RebuildReadModelOutput, PortError> {
        let project_filter = match query.project_id {
            None => None,
            Some(raw) => {
                let id = ProjectId::new(raw).map_err(|e| PortError::Validation(e.to_string()))?;
                if self.projects.find_by_id(&id).await?.is_none() {
                    return Err(PortError::NotFound("project not found".into()));
                }
                Some(id)
            }
        };
        self.index.rebuild(project_filter.as_ref()).await?;
        let status = self.index.status().await?;
        Ok(RebuildReadModelOutput { status })
    }
}
