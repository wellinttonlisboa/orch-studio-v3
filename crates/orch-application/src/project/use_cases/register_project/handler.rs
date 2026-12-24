//! [`RegisterProjectHandler`].

use orch_domain::{DisplayName, Project, ProjectCatalogFields, ProjectId, ProjectPath};

use super::output::RegisterProjectOutput;
use super::query::RegisterProjectQuery;
use crate::project::ports::{ProjectRepository, ProjectWorkspace};
use crate::shared::ports::{Clock, PortError};

/// Registers a workspace directory as a project.
pub struct RegisterProjectHandler<'a> {
    repository: &'a dyn ProjectRepository,
    workspace: &'a dyn ProjectWorkspace,
    clock: &'a dyn Clock,
}

impl<'a> RegisterProjectHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        repository: &'a dyn ProjectRepository,
        workspace: &'a dyn ProjectWorkspace,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { repository, workspace, clock }
    }

    /// Executes the command.
    pub async fn handle(
        &self,
        query: RegisterProjectQuery,
    ) -> Result<RegisterProjectOutput, PortError> {
        let path =
            ProjectPath::new(query.path).map_err(|e| PortError::Validation(e.to_string()))?;
        if !self.workspace.is_directory(&path).await? {
            return Err(PortError::Validation("project path is not a directory".to_owned()));
        }
        let derived_id = query.id_override.unwrap_or_else(|| slug_from_path(path.as_str()));
        let id = ProjectId::new(derived_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.repository.find_by_id(&id).await?.is_some() {
            return Err(PortError::Validation(format!(
                "project id already exists: {}",
                id.as_str()
            )));
        }
        let label = query.display_name.unwrap_or_else(|| folder_label(path.as_str()));
        let display_name =
            DisplayName::new(label).map_err(|e| PortError::Validation(e.to_string()))?;
        let catalog = ProjectCatalogFields::default()
            .with_last_opened_at(self.clock.now_rfc3339());
        let project = Project::new(id, display_name, path, catalog)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.repository.save(&project).await?;
        Ok(RegisterProjectOutput { project })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugifies_folder() {
        assert_eq!(slug_from_path("/tmp/My App"), "my_app");
    }
}
