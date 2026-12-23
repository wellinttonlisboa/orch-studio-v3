//! [`CreateStandaloneRagProjectHandler`].

use std::path::PathBuf;

use orch_domain::{
    DisplayName, InitProjectRequest, Project, ProjectId, ProjectPath, RagConfig,
};

use super::output::CreateStandaloneRagProjectOutput;
use super::query::CreateStandaloneRagProjectQuery;
use crate::project::ports::{ProjectInitializer, ProjectRepository, ProjectWorkspace};
use crate::rag::ports::RagRepository;
use crate::shared::ports::PortError;

/// Creates a dedicated RAG knowledge project.
pub struct CreateStandaloneRagProjectHandler<'a> {
    repository: &'a dyn ProjectRepository,
    workspace: &'a dyn ProjectWorkspace,
    initializer: &'a dyn ProjectInitializer,
    rag: &'a dyn RagRepository,
}

impl<'a> CreateStandaloneRagProjectHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        repository: &'a dyn ProjectRepository,
        workspace: &'a dyn ProjectWorkspace,
        initializer: &'a dyn ProjectInitializer,
        rag: &'a dyn RagRepository,
    ) -> Self {
        Self { repository, workspace, initializer, rag }
    }

    /// Creates the directory tree, bootstraps, enables RAG, and registers.
    pub async fn handle(
        &self,
        query: CreateStandaloneRagProjectQuery,
    ) -> Result<CreateStandaloneRagProjectOutput, PortError> {
        if query.folder_name.trim().is_empty() {
            return Err(PortError::Validation("folder_name is empty".into()));
        }
        let parent = PathBuf::from(&query.parent_path);
        if !parent.is_dir() {
            return Err(PortError::Validation("parent_path is not a directory".into()));
        }
        let project_root = parent.join(&query.folder_name);
        if project_root.exists() {
            return Err(PortError::Validation("target directory already exists".into()));
        }
        tokio::fs::create_dir_all(&project_root)
            .await
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", project_root.display())))?;

        let path =
            ProjectPath::new(project_root.to_string_lossy().into_owned())
                .map_err(|e| PortError::Validation(e.to_string()))?;
        if !self.workspace.is_directory(&path).await? {
            return Err(PortError::Validation("project path is not a directory".into()));
        }

        let slug = slug_from_folder(&query.folder_name);
        let id = ProjectId::new(slug.clone()).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.repository.find_by_id(&id).await?.is_some() {
            return Err(PortError::Validation(format!(
                "project id already exists: {}",
                id.as_str()
            )));
        }

        let label = query
            .display_name
            .clone()
            .unwrap_or_else(|| query.folder_name.clone());
        let display_name =
            DisplayName::new(label).map_err(|e| PortError::Validation(e.to_string()))?;

        let init_request =
            InitProjectRequest::new(path.clone(), Some(display_name.clone()), query.init_git, slug);
        self.initializer.initialize(&init_request).await?;

        let rag_config = RagConfig::default_disabled().with_enabled(true);
        self.rag.save_config(&id, &rag_config).await?;

        let project = Project::new(id, display_name, path)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.repository.save(&project).await?;

        Ok(CreateStandaloneRagProjectOutput { project, rag_config })
    }
}

fn slug_from_folder(folder: &str) -> String {
    let mut out = String::new();
    for ch in folder.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('_') {
            out.push('_');
        }
    }
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() { "rag_project".to_owned() } else { trimmed.to_owned() }
}