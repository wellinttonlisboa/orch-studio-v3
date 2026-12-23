//! [`InitializeProjectHandler`].

use orch_domain::{DisplayName, InitProjectRequest, Project, ProjectId, ProjectPath};

use super::output::InitializeProjectOutput;
use super::query::InitializeProjectQuery;
use crate::project::ports::{ProjectInitializer, ProjectRepository, ProjectWorkspace};
use crate::shared::ports::PortError;

/// Validates a path, bootstraps files, and registers the project.
pub struct InitializeProjectHandler<'a> {
    repository: &'a dyn ProjectRepository,
    workspace: &'a dyn ProjectWorkspace,
    initializer: &'a dyn ProjectInitializer,
}

impl<'a> InitializeProjectHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        repository: &'a dyn ProjectRepository,
        workspace: &'a dyn ProjectWorkspace,
        initializer: &'a dyn ProjectInitializer,
    ) -> Self {
        Self { repository, workspace, initializer }
    }

    /// Executes bootstrap and registration.
    pub async fn handle(
        &self,
        query: InitializeProjectQuery,
    ) -> Result<InitializeProjectOutput, PortError> {
        let path =
            ProjectPath::new(query.path).map_err(|e| PortError::Validation(e.to_string()))?;
        if !self.workspace.is_directory(&path).await? {
            return Err(PortError::Validation("project path is not a directory".to_owned()));
        }

        let slug = slug_from_path(path.as_str());
        let id = ProjectId::new(slug.clone()).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.repository.find_by_id(&id).await?.is_some() {
            return Err(PortError::Validation(format!(
                "project id already exists: {}",
                id.as_str()
            )));
        }

        let init_request = InitProjectRequest::new(
            path.as_str().to_owned(),
            query.display_name.clone(),
            query.init_git,
            slug,
        );
        let bootstrap = self.initializer.initialize(&init_request).await?;

        let label = query.display_name.unwrap_or_else(|| folder_label(path.as_str()));
        let display_name =
            DisplayName::new(label).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = Project::new(id, display_name, path)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.repository.save(&project).await?;

        let result = bootstrap.into_result(project);
        Ok(InitializeProjectOutput { result })
    }
}

fn folder_label(path: &str) -> String {
    std::path::Path::new(path).file_name().and_then(|s| s.to_str()).unwrap_or("Project").to_owned()
}

fn slug_from_path(path: &str) -> String {
    let raw = folder_label(path);
    let mut out = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('_') {
            out.push('_');
        }
    }
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() { "project".to_owned() } else { trimmed.to_owned() }
}
