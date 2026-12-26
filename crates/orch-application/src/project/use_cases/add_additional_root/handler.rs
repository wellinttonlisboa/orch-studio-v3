#![allow(missing_docs)]
use orch_domain::{AdditionalRoot, AdditionalRootId, OverlayMode, ProjectId, ProjectPath};

use super::output::AddAdditionalRootOutput;
use super::query::AddAdditionalRootQuery;
use crate::project::ports::{AdditionalRootRepository, ProjectRepository};
use crate::shared::ports::PortError;

/// `AddAdditionalRootHandler` application handler.
pub struct AddAdditionalRootHandler<'a> {
    projects: &'a dyn ProjectRepository,
    roots: &'a dyn AdditionalRootRepository,
}

impl<'a> AddAdditionalRootHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        roots: &'a dyn AdditionalRootRepository,
    ) -> Self {
        Self { projects, roots }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: AddAdditionalRootQuery,
    ) -> Result<AddAdditionalRootOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".into()))?;
        let root_path = ProjectPath::new(project.path().as_str())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let id =
            AdditionalRootId::new(query.id).map_err(|e| PortError::Validation(e.to_string()))?;
        let overlay = OverlayMode::from_str_token(&query.overlay_mode).ok_or_else(|| {
            PortError::Validation(format!("invalid overlay_mode: {}", query.overlay_mode))
        })?;
        let item = AdditionalRoot::new(id, query.label, query.path, query.read_only, overlay)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.roots.add(&root_path, &item).await?;
        Ok(AddAdditionalRootOutput { root: item })
    }
}
