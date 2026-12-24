//! [`CreateStandaloneRagProjectHandler`].

use orch_domain::{
    DisplayName, InitProjectRequest, Project, ProjectCatalogFields, ProjectHealthStatus, ProjectId,
    ProjectKind, RagConfig,
};

use super::folder_name::validate_folder_name;
use super::output::CreateStandaloneRagProjectOutput;
use super::query::CreateStandaloneRagProjectQuery;
use crate::project::ports::{ProjectInitializer, ProjectRepository, ProjectWorkspace};
use crate::rag::ports::{RagRepository, StandaloneRagProjectWorkspace};
use crate::shared::ports::{Clock, PortError};

/// Creates a dedicated RAG knowledge project.
pub struct CreateStandaloneRagProjectHandler<'a> {
    repository: &'a dyn ProjectRepository,
    workspace: &'a dyn ProjectWorkspace,
    standalone_workspace: &'a dyn StandaloneRagProjectWorkspace,
    initializer: &'a dyn ProjectInitializer,
    rag: &'a dyn RagRepository,
    clock: &'a dyn Clock,
}

impl<'a> CreateStandaloneRagProjectHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        repository: &'a dyn ProjectRepository,
        workspace: &'a dyn ProjectWorkspace,
        standalone_workspace: &'a dyn StandaloneRagProjectWorkspace,
        initializer: &'a dyn ProjectInitializer,
        rag: &'a dyn RagRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { repository, workspace, standalone_workspace, initializer, rag, clock }
    }

    /// Creates the directory tree, bootstraps, registers the project, then enables RAG.
    pub async fn handle(
        &self,
        query: CreateStandaloneRagProjectQuery,
    ) -> Result<CreateStandaloneRagProjectOutput, PortError> {
        validate_folder_name(&query.folder_name)?;
        let path = self
            .standalone_workspace
            .prepare_directory(&query.parent_path, &query.folder_name)
            .await?;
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

        let label = query.display_name.clone().unwrap_or_else(|| query.folder_name.clone());
        let display_name =
            DisplayName::new(label).map_err(|e| PortError::Validation(e.to_string()))?;

        let init_request =
            InitProjectRequest::new(path.clone(), Some(display_name.clone()), query.init_git, slug);
        self.initializer.initialize(&init_request).await?;

        let catalog = ProjectCatalogFields::default()
            .with_kind(ProjectKind::StandaloneRag)
            .with_health_status(ProjectHealthStatus::Ready)
            .with_last_opened_at(self.clock.now_rfc3339());
        let project = Project::new(id.clone(), display_name, path, catalog)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.repository.save(&project).await?;

        let rag_config = RagConfig::default_disabled().with_enabled(true);
        self.rag.save_config(&id, &rag_config).await?;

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
