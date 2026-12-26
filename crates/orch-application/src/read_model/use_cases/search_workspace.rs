//! [`SearchWorkspaceHandler`].

use crate::project::ports::ProjectRepository;
use crate::read_model::ports::ReadModelIndex;
use crate::shared::ports::PortError;
use orch_domain::{ProjectId, WorkspaceSearchHit};

/// Workspace index search request.
#[derive(Debug, Clone)]
pub struct SearchWorkspaceQuery {
    /// User query string (non-empty).
    pub query: String,
    /// Optional project scope.
    pub project_id: Option<String>,
    /// Maximum hits (default applied in handler when zero).
    pub limit: u32,
}

/// Matching index rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchWorkspaceOutput {
    /// Ordered search hits.
    pub hits: Vec<WorkspaceSearchHit>,
}

const DEFAULT_LIMIT: u32 = 25;
const MAX_LIMIT: u32 = 100;

/// Queries the derived SQLite workspace index.
pub struct SearchWorkspaceHandler<'a> {
    index: &'a dyn ReadModelIndex,
    projects: &'a dyn ProjectRepository,
}

impl<'a> SearchWorkspaceHandler<'a> {
    /// Creates the handler.
    pub const fn new(index: &'a dyn ReadModelIndex, projects: &'a dyn ProjectRepository) -> Self {
        Self { index, projects }
    }

    /// Executes a scoped search.
    pub async fn handle(
        &self,
        query: SearchWorkspaceQuery,
    ) -> Result<SearchWorkspaceOutput, PortError> {
        let trimmed = query.query.trim();
        if trimmed.is_empty() {
            return Err(PortError::Validation("query must not be empty".into()));
        }
        let limit = if query.limit == 0 { DEFAULT_LIMIT } else { query.limit.min(MAX_LIMIT) };
        let project_scope = match query.project_id {
            None => None,
            Some(raw) => {
                let id = ProjectId::new(raw).map_err(|e| PortError::Validation(e.to_string()))?;
                if self.projects.find_by_id(&id).await?.is_none() {
                    return Err(PortError::NotFound("project not found".into()));
                }
                Some(id)
            }
        };
        let hits = self.index.search(trimmed, project_scope.as_ref(), limit).await?;
        Ok(SearchWorkspaceOutput { hits })
    }
}
