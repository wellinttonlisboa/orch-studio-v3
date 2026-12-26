//! Toggle project favorite use case.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::{Project, ProjectId};

/// Command to flip the favorite flag for a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToggleProjectFavoriteQuery {
    /// Registry project id.
    pub project_id: String,
    /// When set, assigns the favorite flag instead of toggling.
    pub favorite: Option<bool>,
}

/// Updated project after favorite mutation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToggleProjectFavoriteOutput {
    /// Saved project.
    pub project: Project,
}

/// Flips or assigns the favorite flag on a project.
pub struct ToggleProjectFavoriteHandler<'a> {
    repository: &'a dyn ProjectRepository,
}

impl<'a> ToggleProjectFavoriteHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(repository: &'a dyn ProjectRepository) -> Self {
        Self { repository }
    }

    /// Executes the command.
    pub async fn handle(
        &self,
        query: ToggleProjectFavoriteQuery,
    ) -> Result<ToggleProjectFavoriteOutput, PortError> {
        let id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let Some(project) = self.repository.find_by_id(&id).await? else {
            return Err(PortError::Validation("project not found".to_owned()));
        };
        let favorite = query.favorite.unwrap_or(!project.catalog().favorite());
        let catalog = project.catalog().clone().with_favorite(favorite);
        let updated = project.with_catalog(catalog);
        self.repository.save(&updated).await?;
        Ok(ToggleProjectFavoriteOutput { project: updated })
    }
}

#[cfg(test)]
mod tests {
    use async_trait::async_trait;
    use orch_domain::{DisplayName, Project, ProjectCatalogFields, ProjectId, ProjectPath};

    use super::*;

    struct MemoryRepo(std::sync::Mutex<Vec<Project>>);

    #[async_trait]
    impl ProjectRepository for MemoryRepo {
        async fn list(&self) -> Result<Vec<Project>, PortError> {
            Ok(self.0.lock().expect("lock").clone())
        }

        async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, PortError> {
            Ok(self.0.lock().expect("lock").iter().find(|p| p.id() == id).cloned())
        }

        async fn save(&self, project: &Project) -> Result<(), PortError> {
            let mut list = self.0.lock().expect("lock");
            if let Some(idx) = list.iter().position(|p| p.id() == project.id()) {
                list[idx] = project.clone();
            }
            drop(list);
            Ok(())
        }

        async fn remove(&self, _id: &ProjectId) -> Result<(), PortError> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn toggles_favorite_flag() {
        let project = Project::new(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new("/tmp/demo").expect("path"),
            ProjectCatalogFields::default(),
        )
        .expect("project");
        let repo = MemoryRepo(std::sync::Mutex::new(vec![project]));
        let handler = ToggleProjectFavoriteHandler::new(&repo);
        let out = handler
            .handle(ToggleProjectFavoriteQuery { project_id: "demo".to_owned(), favorite: None })
            .await
            .expect("toggle");
        assert!(out.project.catalog().favorite());
    }
}
