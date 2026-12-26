//! [`ListProjectFilesHandler`].

use crate::project::ports::ProjectRepository;
use crate::project_files::ports::ProjectFileLister;
use crate::shared::ports::PortError;
use orch_domain::{ProjectFileEntry, ProjectId};

/// Query for one directory level in the project worktree.
pub struct ListProjectFilesQuery {
    /// Registered project id.
    pub project_id: String,
    /// Directory relative to project root (empty = root).
    pub root_relative: String,
    /// Optional case-insensitive substring filter on entry names.
    pub search: Option<String>,
}

/// Directory listing result.
pub struct ListProjectFilesOutput {
    /// Entries sorted by name (directories first).
    pub entries: Vec<ProjectFileEntry>,
}

/// Lists one directory level for a registered project.
pub struct ListProjectFilesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    lister: &'a dyn ProjectFileLister,
}

impl<'a> ListProjectFilesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        lister: &'a dyn ProjectFileLister,
    ) -> Self {
        Self { projects, lister }
    }

    /// Lists files and directories under `root_relative`.
    pub async fn handle(
        &self,
        query: ListProjectFilesQuery,
    ) -> Result<ListProjectFilesOutput, PortError> {
        let id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
        let root_relative = normalize_root_relative(&query.root_relative)?;
        let entries = self
            .lister
            .list_directory(project.path(), &root_relative, query.search.as_deref())
            .await?;
        Ok(ListProjectFilesOutput { entries })
    }
}

fn normalize_root_relative(raw: &str) -> Result<String, PortError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    if trimmed.contains("..") {
        return Err(PortError::Validation("invalid relative path".to_owned()));
    }
    Ok(trimmed.replace('\\', "/"))
}
