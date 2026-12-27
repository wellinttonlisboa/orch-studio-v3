//! RegisterProject use case.

use crate::project::ports::{ProjectRepository, ProjectWorkspace};
use crate::shared::ports::{Clock, PortError};
use domain::{DisplayName, Project, ProjectCatalogFields, ProjectId, ProjectPath};

/// Input for the use case.
pub struct RegisterProjectQuery {
    /// Absolute filesystem path to the project repository.
    pub path: String,
    /// Optional display name; derived from disk when omitted.
    pub display_name: Option<String>,
    /// Optional stable project id override.
    pub id_override: Option<String>,
}

/// Successful result.
/// Result payload.
pub struct RegisterProjectOutput {
    /// Newly registered project aggregate.
    pub project: domain::Project,
}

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
        let path = ProjectPath::new(query.path).map_err(PortError::rejected)?;
        if !self.workspace.is_directory(&path).await? {
            return Err(PortError::invalid("project.not_a_folder", ""));
        }
        let derived_id = query.id_override.unwrap_or_else(|| slug_from_path(path.as_str()));
        let id = ProjectId::new(derived_id).map_err(PortError::rejected)?;
        let known = self.repository.find_by_id(&id).await?;
        if let Some(own) = &known
            && own.catalog().is_archived()
            && own.path() == &path
        {
            // Whoever adds the folder again wants the project back, with what it had.
            let catalog = own.catalog().clone().with_archived_at(None);
            let project = own.clone().with_catalog(catalog);
            self.repository.save(&project).await?;
            return Ok(RegisterProjectOutput { project });
        }
        if known.is_some() {
            return Err(PortError::invalid("project.id_taken", id.as_str()));
        }
        let label = query.display_name.unwrap_or_else(|| folder_label(path.as_str()));
        let display_name = DisplayName::new(label).map_err(PortError::rejected)?;
        let catalog = ProjectCatalogFields::default().with_last_opened_at(self.clock.now_rfc3339());
        let project = Project::new(id, display_name, path, catalog).map_err(PortError::rejected)?;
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
