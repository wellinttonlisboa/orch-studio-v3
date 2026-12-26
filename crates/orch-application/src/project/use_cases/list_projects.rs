//! List projects use case.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::Project;

/// Lists all registered projects (Phase 0 — no filters).
#[derive(Debug, Clone, Copy, Default)]
pub struct ListProjectsQuery;

/// Result of [`ListProjectsHandler`].
#[derive(Debug, Clone, PartialEq, Eq)]
/// Result payload.
pub struct ListProjectsOutput {
    /// Registered projects.
    pub projects: Vec<Project>,
}

/// Loads projects through the repository port.
pub struct ListProjectsHandler<'a> {
    repository: &'a dyn ProjectRepository,
}

impl<'a> ListProjectsHandler<'a> {
    /// Creates the handler with an injected repository.
    #[must_use]
    pub const fn new(repository: &'a dyn ProjectRepository) -> Self {
        Self { repository }
    }

    /// Executes the query.
    pub async fn handle(&self, _query: ListProjectsQuery) -> Result<ListProjectsOutput, PortError> {
        let projects = self.repository.list().await?;
        Ok(ListProjectsOutput { projects })
    }
}

#[cfg(test)]
mod tests {
    use orch_domain::{DisplayName, Project, ProjectId, ProjectPath};

    use super::*;
    use crate::project::ports::ProjectRepository;
    use async_trait::async_trait;

    struct EmptyRepo;

    #[async_trait]
    impl ProjectRepository for EmptyRepo {
        async fn list(&self) -> Result<Vec<Project>, PortError> {
            Ok(vec![])
        }

        async fn find_by_id(
            &self,
            _id: &orch_domain::ProjectId,
        ) -> Result<Option<Project>, PortError> {
            Ok(None)
        }

        async fn save(&self, _project: &Project) -> Result<(), PortError> {
            Ok(())
        }

        async fn remove(&self, _id: &orch_domain::ProjectId) -> Result<(), PortError> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn empty_list() {
        let repo = EmptyRepo;
        let handler = ListProjectsHandler::new(&repo);
        let out = handler.handle(ListProjectsQuery).await.expect("ok");
        assert_eq!(out.projects.len(), 0);
    }

    #[tokio::test]
    async fn returns_domain_projects() {
        struct OneRepo;

        #[async_trait]
        impl ProjectRepository for OneRepo {
            async fn list(&self) -> Result<Vec<Project>, PortError> {
                Ok(vec![
                    Project::with_default_catalog(
                        ProjectId::new("demo").expect("id"),
                        DisplayName::new("Demo").expect("name"),
                        ProjectPath::new("/tmp/demo").expect("path"),
                    )
                    .expect("project"),
                ])
            }

            async fn find_by_id(&self, _id: &ProjectId) -> Result<Option<Project>, PortError> {
                Ok(None)
            }

            async fn save(&self, _project: &Project) -> Result<(), PortError> {
                Ok(())
            }

            async fn remove(&self, _id: &ProjectId) -> Result<(), PortError> {
                Ok(())
            }
        }

        let handler = ListProjectsHandler::new(&OneRepo);
        let out = handler.handle(ListProjectsQuery).await.expect("ok");
        assert_eq!(out.projects.len(), 1);
    }
}
