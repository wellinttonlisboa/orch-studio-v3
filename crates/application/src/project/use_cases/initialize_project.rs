//! Initialize project use case.

use crate::project::ports::{
    NewProjectDefaultsStore, ProjectInitializer, ProjectRepository, ProjectWorkspace,
};
use crate::shared::ports::{Clock, PortError};
use domain::{
    DisplayName, InitProjectRequest, Project, ProjectCatalogFields, ProjectHealthStatus, ProjectId,
    ProjectInitResult, ProjectPath,
};

/// Registers a workspace after writing starter files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitializeProjectQuery {
    /// Workspace root path.
    pub path: String,
    /// Optional display name.
    pub display_name: Option<String>,
    /// Run `git init` when not already a repository.
    /// Without an answer, what was chosen for new projects.
    pub init_git: Option<bool>,
}

/// Initialize handler result.
#[derive(Debug, Clone, PartialEq, Eq)]
/// Result payload.
pub struct InitializeProjectOutput {
    /// Bootstrap outcome including registered project.
    pub result: ProjectInitResult,
}

/// Validates a path, bootstraps files, and registers the project.
pub struct InitializeProjectHandler<'a> {
    repository: &'a dyn ProjectRepository,
    workspace: &'a dyn ProjectWorkspace,
    initializer: &'a dyn ProjectInitializer,
    defaults: &'a dyn NewProjectDefaultsStore,
    clock: &'a dyn Clock,
}

impl<'a> InitializeProjectHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        repository: &'a dyn ProjectRepository,
        workspace: &'a dyn ProjectWorkspace,
        initializer: &'a dyn ProjectInitializer,
        defaults: &'a dyn NewProjectDefaultsStore,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { repository, workspace, initializer, defaults, clock }
    }

    /// Executes bootstrap and registration.
    pub async fn handle(
        &self,
        query: InitializeProjectQuery,
    ) -> Result<InitializeProjectOutput, PortError> {
        let path = ProjectPath::new(query.path).map_err(PortError::rejected)?;
        if !self.workspace.is_directory(&path).await? {
            return Err(PortError::invalid("project.not_a_folder", ""));
        }

        let init_git = match query.init_git {
            Some(chosen) => chosen,
            None => self.defaults.load().await?.create_repository,
        };
        let slug = slug_from_path(path.as_str());
        let id = ProjectId::new(slug.clone()).map_err(PortError::rejected)?;

        let init_display = query
            .display_name
            .as_deref()
            .map(DisplayName::new)
            .transpose()
            .map_err(PortError::rejected)?;

        if let Some(existing) =
            find_by_workspace_path(self.repository, self.workspace, &path).await?
        {
            let init_request = InitProjectRequest::new(
                path.clone(),
                init_display,
                init_git,
                existing.id().as_str().to_owned(),
            );
            let bootstrap = self.initializer.initialize(&init_request).await?;
            let catalog = existing
                .catalog()
                .clone()
                .with_health_status(ProjectHealthStatus::Ready)
                .with_last_opened_at(self.clock.now_rfc3339());
            let updated = existing.with_catalog(catalog);
            self.repository.save(&updated).await?;
            let result = bootstrap.into_result(updated);
            return Ok(InitializeProjectOutput { result });
        }

        if self.repository.find_by_id(&id).await?.is_some() {
            return Err(PortError::invalid("project.id_taken", id.as_str()));
        }

        let init_request =
            InitProjectRequest::new(path.clone(), init_display, init_git, slug.clone());

        let display_name = resolve_display_name(path.as_str(), query.display_name.as_deref())?;
        let bootstrap = self.initializer.initialize(&init_request).await?;

        let catalog = ProjectCatalogFields::default()
            .with_health_status(ProjectHealthStatus::Ready)
            .with_last_opened_at(self.clock.now_rfc3339());
        let project = Project::new(id, display_name, path, catalog).map_err(PortError::rejected)?;
        self.repository.save(&project).await?;

        let result = bootstrap.into_result(project);
        Ok(InitializeProjectOutput { result })
    }
}

fn resolve_display_name(path: &str, override_name: Option<&str>) -> Result<DisplayName, PortError> {
    let label = override_name.map_or_else(|| folder_label(path), str::to_owned);
    DisplayName::new(label).map_err(PortError::rejected)
}

fn folder_label(path: &str) -> String {
    std::path::Path::new(path).file_name().and_then(|s| s.to_str()).unwrap_or("Project").to_owned()
}

async fn find_by_workspace_path(
    repository: &dyn ProjectRepository,
    workspace: &dyn ProjectWorkspace,
    target: &ProjectPath,
) -> Result<Option<Project>, PortError> {
    let target_raw = target.as_str();
    let target_canonical = workspace.try_canonicalize(target).await;

    for project in repository.list().await? {
        if project.path().as_str() == target_raw {
            return Ok(Some(project));
        }
        let Some(stored_canonical) = workspace.try_canonicalize(project.path()).await else {
            continue;
        };
        let Some(ref target_canonical) = target_canonical else {
            continue;
        };
        if stored_canonical == *target_canonical {
            return Ok(Some(project));
        }
    }
    Ok(None)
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
    use domain::{InitProjectRequest, NewProjectDefaults};

    use super::*;
    use crate::project::ports::{ProjectInitBootstrap, ProjectInitializer};

    struct Chosen(NewProjectDefaults);

    #[async_trait]
    impl NewProjectDefaultsStore for Chosen {
        async fn load(&self) -> Result<NewProjectDefaults, PortError> {
            Ok(self.0)
        }

        async fn save(&self, _: NewProjectDefaults) -> Result<(), PortError> {
            Ok(())
        }
    }

    struct DirWorkspace;

    #[async_trait]
    impl ProjectWorkspace for DirWorkspace {
        async fn is_directory(&self, _path: &ProjectPath) -> Result<bool, PortError> {
            Ok(true)
        }

        async fn try_canonicalize(&self, _path: &ProjectPath) -> Option<String> {
            None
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

    struct FixedClock;

    impl Clock for FixedClock {
        fn now_rfc3339(&self) -> String {
            "2020-01-01T00:00:00Z".to_owned()
        }

        fn unix_millis(&self) -> u64 {
            0
        }
    }

    fn temp_workspace_dir(label: &str) -> String {
        let dir = std::env::temp_dir().join(format!("studio-init-{label}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp workspace");
        dir.to_string_lossy().into_owned()
    }

    #[tokio::test]
    async fn reinitializes_when_workspace_path_is_already_registered() {
        let path = temp_workspace_dir("slug");
        let id = ProjectId::new(slug_from_path(&path)).expect("id");
        let project = Project::with_default_catalog(
            id.clone(),
            DisplayName::new("Existing").expect("name"),
            ProjectPath::new(&path).expect("path"),
        )
        .expect("project");
        let repo = MemoryRepo { projects: std::sync::Mutex::new(vec![project]) };
        let initializer = TrackingInitializer { called: AtomicBool::new(false) };
        let defaults = Chosen(NewProjectDefaults::default());
        let handler = InitializeProjectHandler::new(
            &repo,
            &DirWorkspace,
            &initializer,
            &defaults,
            &FixedClock,
        );
        let out = handler
            .handle(InitializeProjectQuery {
                path: path.clone(),
                display_name: None,
                init_git: Some(false),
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
        let project = Project::with_default_catalog(
            id.clone(),
            DisplayName::new("Custom").expect("name"),
            ProjectPath::new(&path).expect("path"),
        )
        .expect("project");
        let repo = MemoryRepo { projects: std::sync::Mutex::new(vec![project]) };
        let initializer = TrackingInitializer { called: AtomicBool::new(false) };
        let defaults = Chosen(NewProjectDefaults::default());
        let handler = InitializeProjectHandler::new(
            &repo,
            &DirWorkspace,
            &initializer,
            &defaults,
            &FixedClock,
        );
        let out = handler
            .handle(InitializeProjectQuery { path, display_name: None, init_git: Some(false) })
            .await
            .expect("idempotent init by path");
        assert_eq!(out.result.project().id().as_str(), "custom-studio");
        assert!(initializer.called.load(Ordering::SeqCst));
    }

    #[tokio::test]
    async fn initializes_new_project_when_registry_has_missing_workspace_path() {
        let stale = Project::with_default_catalog(
            ProjectId::new("orphan").expect("id"),
            DisplayName::new("Orphan").expect("name"),
            ProjectPath::new("/tmp/code-studio-init-orphan-missing-directory").expect("path"),
        )
        .expect("project");
        let new_path = temp_workspace_dir("fresh");
        let expected_id = slug_from_path(&new_path);
        let repo = MemoryRepo { projects: std::sync::Mutex::new(vec![stale]) };
        let initializer = TrackingInitializer { called: AtomicBool::new(false) };
        let defaults = Chosen(NewProjectDefaults::default());
        let handler = InitializeProjectHandler::new(
            &repo,
            &DirWorkspace,
            &initializer,
            &defaults,
            &FixedClock,
        );
        let out = handler
            .handle(InitializeProjectQuery {
                path: new_path,
                display_name: None,
                init_git: Some(false),
            })
            .await
            .expect("init despite stale registry row");
        assert_eq!(out.result.project().id().as_str(), expected_id.as_str());
        assert!(initializer.called.load(Ordering::SeqCst));
    }

    #[tokio::test]
    async fn rejects_blank_display_name_before_bootstrap() {
        let initializer = TrackingInitializer { called: AtomicBool::new(false) };
        let defaults = Chosen(NewProjectDefaults::default());
        let handler = InitializeProjectHandler::new(
            &EmptyRepo,
            &DirWorkspace,
            &initializer,
            &defaults,
            &FixedClock,
        );
        let err = handler
            .handle(InitializeProjectQuery {
                path: "/tmp/code-studio-init-test".to_owned(),
                display_name: Some("   ".to_owned()),
                init_git: Some(false),
            })
            .await
            .expect_err("validation");
        assert!(matches!(err, PortError::Validation(_)));
        assert!(!initializer.called.load(Ordering::SeqCst));
    }
}
