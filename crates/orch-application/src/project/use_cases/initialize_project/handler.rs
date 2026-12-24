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

        let init_display = query
            .display_name
            .as_deref()
            .map(DisplayName::new)
            .transpose()
            .map_err(|e| PortError::Validation(e.to_string()))?;

        if let Some(existing) = find_by_workspace_path(self.repository, &path).await? {
            let init_request = InitProjectRequest::new(
                path.clone(),
                init_display,
                query.init_git,
                existing.id().as_str().to_owned(),
            );
            let bootstrap = self.initializer.initialize(&init_request).await?;
            let result = bootstrap.into_result(existing);
            return Ok(InitializeProjectOutput { result });
        }

        if self.repository.find_by_id(&id).await?.is_some() {
            return Err(PortError::Validation(format!(
                "project id already exists: {}",
                id.as_str()
            )));
        }

        let init_request =
            InitProjectRequest::new(path.clone(), init_display, query.init_git, slug.clone());

        let display_name = resolve_display_name(path.as_str(), query.display_name.as_deref())?;
        let bootstrap = self.initializer.initialize(&init_request).await?;

        let project = Project::new(id, display_name, path)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.repository.save(&project).await?;

        let result = bootstrap.into_result(project);
        Ok(InitializeProjectOutput { result })
    }
}

fn resolve_display_name(path: &str, override_name: Option<&str>) -> Result<DisplayName, PortError> {
    let label = override_name.map_or_else(|| folder_label(path), str::to_owned);
    DisplayName::new(label).map_err(|e| PortError::Validation(e.to_string()))
}

fn folder_label(path: &str) -> String {
    std::path::Path::new(path).file_name().and_then(|s| s.to_str()).unwrap_or("Project").to_owned()
}

async fn find_by_workspace_path(
    repository: &dyn ProjectRepository,
    target: &ProjectPath,
) -> Result<Option<Project>, PortError> {
    let target_canonical = canonicalize_path(target.as_str())?;
    for project in repository.list().await? {
        let stored_canonical = canonicalize_path(project.path().as_str())?;
        if stored_canonical == target_canonical {
            return Ok(Some(project));
        }
    }
    Ok(None)
}

fn canonicalize_path(raw: &str) -> Result<String, PortError> {
    std::fs::canonicalize(raw)
        .map(|path| path.to_string_lossy().into_owned())
        .map_err(|error| PortError::Validation(format!("canonicalize path {raw}: {error}")))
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
    use std::sync::atomic::{AtomicBool, Ordering};

    use async_trait::async_trait;
    use orch_domain::InitProjectRequest;

    use super::*;
    use crate::project::ports::{ProjectInitBootstrap, ProjectInitializer};

    struct DirWorkspace;

    #[async_trait]
    impl ProjectWorkspace for DirWorkspace {
        async fn is_directory(&self, _path: &ProjectPath) -> Result<bool, PortError> {
            Ok(true)
        }
    }

    struct EmptyRepo;

    #[async_trait]
    impl ProjectRepository for EmptyRepo {
        async fn list(&self) -> Result<Vec<Project>, PortError> {
            Ok(vec![])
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

    struct TrackingInitializer {
        called: AtomicBool,
    }

    #[async_trait]
    impl ProjectInitializer for TrackingInitializer {
        async fn initialize(
            &self,
            _request: &InitProjectRequest,
        ) -> Result<ProjectInitBootstrap, PortError> {
            self.called.store(true, Ordering::SeqCst);
            Ok(ProjectInitBootstrap {
                created_files: vec![],
                skipped_files: vec![],
                git_initialized: false,
            })
        }
    }

    struct MemoryRepo {
        projects: std::sync::Mutex<Vec<Project>>,
    }

    #[async_trait]
    impl ProjectRepository for MemoryRepo {
        async fn list(&self) -> Result<Vec<Project>, PortError> {
            Ok(self.projects.lock().expect("lock").clone())
        }

        async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, PortError> {
            Ok(self
                .projects
                .lock()
                .expect("lock")
                .iter()
                .find(|p| p.id().as_str() == id.as_str())
                .cloned())
        }

        async fn save(&self, project: &Project) -> Result<(), PortError> {
            let mut list = self.projects.lock().expect("lock");
            if let Some(idx) = list.iter().position(|p| p.id().as_str() == project.id().as_str()) {
                list[idx] = project.clone();
            } else {
                list.push(project.clone());
            }
            drop(list);
            Ok(())
        }

        async fn remove(&self, _id: &ProjectId) -> Result<(), PortError> {
            Ok(())
        }
    }

    fn temp_workspace_dir(label: &str) -> String {
        let dir = std::env::temp_dir().join(format!("orch-init-{label}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp workspace");
        dir.to_string_lossy().into_owned()
    }

    #[tokio::test]
    async fn reinitializes_when_workspace_path_is_already_registered() {
        let path = temp_workspace_dir("slug");
        let id = ProjectId::new(slug_from_path(&path)).expect("id");
        let project = Project::new(
            id.clone(),
            DisplayName::new("Existing").expect("name"),
            ProjectPath::new(&path).expect("path"),
        )
        .expect("project");
        let repo = MemoryRepo { projects: std::sync::Mutex::new(vec![project]) };
        let initializer = TrackingInitializer { called: AtomicBool::new(false) };
        let handler = InitializeProjectHandler::new(&repo, &DirWorkspace, &initializer);
        let out = handler
            .handle(InitializeProjectQuery {
                path: path.clone(),
                display_name: None,
                init_git: false,
            })
            .await
            .expect("idempotent init");
        assert_eq!(out.result.project().id().as_str(), id.as_str());
        assert!(initializer.called.load(Ordering::SeqCst));
    }

    #[tokio::test]
    async fn reinitializes_when_workspace_registered_with_custom_id() {
        let path = temp_workspace_dir("custom");
        let id = ProjectId::new("custom-studio").expect("id");
        let project = Project::new(
            id.clone(),
            DisplayName::new("Custom").expect("name"),
            ProjectPath::new(&path).expect("path"),
        )
        .expect("project");
        let repo = MemoryRepo { projects: std::sync::Mutex::new(vec![project]) };
        let initializer = TrackingInitializer { called: AtomicBool::new(false) };
        let handler = InitializeProjectHandler::new(&repo, &DirWorkspace, &initializer);
        let out = handler
            .handle(InitializeProjectQuery { path, display_name: None, init_git: false })
            .await
            .expect("idempotent init by path");
        assert_eq!(out.result.project().id().as_str(), "custom-studio");
        assert!(initializer.called.load(Ordering::SeqCst));
    }

    #[tokio::test]
    async fn rejects_blank_display_name_before_bootstrap() {
        let initializer = TrackingInitializer { called: AtomicBool::new(false) };
        let handler = InitializeProjectHandler::new(&EmptyRepo, &DirWorkspace, &initializer);
        let err = handler
            .handle(InitializeProjectQuery {
                path: "/tmp/orch-init-test".to_owned(),
                display_name: Some("   ".to_owned()),
                init_git: false,
            })
            .await
            .expect_err("validation");
        assert!(matches!(err, PortError::Validation(_)));
        assert!(!initializer.called.load(Ordering::SeqCst));
    }
}
