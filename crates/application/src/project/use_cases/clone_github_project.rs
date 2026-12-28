//! Clone GitHub project use case.

use crate::project::ports::{
    GitRepositoryCloner, NewProjectDefaultsStore, ProjectInitializer, ProjectRepository,
    ProjectWorkspace, WorkspaceInspector,
};
use crate::shared::ports::{Clock, PortError};
use domain::{
    DisplayName, GitHubRepoRef, InitProjectRequest, Project, ProjectCatalogFields,
    ProjectHealthStatus, ProjectId, ProjectInitResult, ProjectPath, WorkspacePath,
};

/// Command to clone a GitHub repository and register it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneGitHubProjectQuery {
    /// Shorthand, HTTPS, or SSH GitHub repository reference.
    pub repo: String,
    /// Folder that gets the one of the repository.
    pub parent_dir: String,
    /// Optional display label override.
    pub display_name: Option<String>,
}

/// Cloned and registered project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneGitHubProjectOutput {
    /// Registered project aggregate.
    pub project: Project,
    /// Initialization summary when Code Studio bootstrap ran.
    pub init_result: Option<ProjectInitResult>,
}

/// Validates inputs, clones from GitHub, optionally bootstraps, and registers the project.
pub struct CloneGitHubProjectHandler<'a> {
    repository: &'a dyn ProjectRepository,
    workspace: &'a dyn ProjectWorkspace,
    cloner: &'a dyn GitRepositoryCloner,
    initializer: &'a dyn ProjectInitializer,
    inspector: &'a dyn WorkspaceInspector,
    defaults: &'a dyn NewProjectDefaultsStore,
    clock: &'a dyn Clock,
}

impl<'a> CloneGitHubProjectHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        repository: &'a dyn ProjectRepository,
        workspace: &'a dyn ProjectWorkspace,
        cloner: &'a dyn GitRepositoryCloner,
        initializer: &'a dyn ProjectInitializer,
        inspector: &'a dyn WorkspaceInspector,
        defaults: &'a dyn NewProjectDefaultsStore,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { repository, workspace, cloner, initializer, inspector, defaults, clock }
    }

    /// Executes the clone workflow.
    pub async fn handle(
        &self,
        query: CloneGitHubProjectQuery,
    ) -> Result<CloneGitHubProjectOutput, PortError> {
        let repo = GitHubRepoRef::parse(&query.repo).map_err(PortError::rejected)?;
        let folder = std::path::Path::new(query.parent_dir.trim()).join(repo.repo());
        let destination = WorkspacePath::new(folder.to_string_lossy().into_owned())
            .map_err(PortError::rejected)?;

        self.cloner.clone_repository(&repo, &destination).await?;

        let path =
            ProjectPath::new(destination.as_str().to_owned()).map_err(PortError::rejected)?;
        if !self.workspace.is_directory(&path).await? {
            return Err(PortError::invalid("project.not_cloned", ""));
        }

        let analysis = self.inspector.analyze(path.as_str()).await?;
        let stack_tags = analysis
            .detected_stacks()
            .iter()
            .map(|stack| stack.id().to_owned())
            .collect::<Vec<_>>();

        let derived_id = slug_from_path(path.as_str());
        let id = ProjectId::new(derived_id.clone()).map_err(PortError::rejected)?;
        if self.repository.find_by_id(&id).await?.is_some() {
            return Err(PortError::invalid("project.id_taken", id.as_str()));
        }

        let label = query.display_name.clone().unwrap_or_else(|| folder_label(path.as_str()));
        let display_name = DisplayName::new(label).map_err(PortError::rejected)?;

        let mut catalog = ProjectCatalogFields::default()
            .with_stack_tags(stack_tags)
            .with_last_opened_at(self.clock.now_rfc3339());

        let mut init_result = None;
        if self.defaults.load().await?.prepare_after_clone {
            let init_request = InitProjectRequest::new(
                path.clone(),
                Some(display_name.clone()),
                false,
                derived_id,
            );
            let bootstrap = self.initializer.initialize(&init_request).await?;
            catalog = catalog.with_health_status(ProjectHealthStatus::Ready);
            let project = Project::new(id.clone(), display_name.clone(), path.clone(), catalog)
                .map_err(PortError::rejected)?;
            init_result = Some(bootstrap.into_result(project.clone()));
            self.repository.save(&project).await?;
            return Ok(CloneGitHubProjectOutput { project, init_result });
        }

        catalog = catalog.with_health_status(ProjectHealthStatus::from_bootstrap_markers(
            analysis.has_project_folder(),
            analysis.has_agents_md(),
        ));
        let project = Project::new(id, display_name, path, catalog).map_err(PortError::rejected)?;
        self.repository.save(&project).await?;
        Ok(CloneGitHubProjectOutput { project, init_result })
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
    use std::sync::atomic::{AtomicBool, Ordering};

    use async_trait::async_trait;
    use domain::{
        GitHubRepoRef, InitProjectRequest, NewProjectDefaults, ProjectAnalysis, WorkspacePath,
    };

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

    struct MockCloner;

    #[async_trait]
    impl GitRepositoryCloner for MockCloner {
        async fn clone_repository(
            &self,
            _repo: &GitHubRepoRef,
            _destination: &WorkspacePath,
        ) -> Result<(), PortError> {
            Ok(())
        }
    }

    struct MockInspector;

    #[async_trait]
    impl WorkspaceInspector for MockInspector {
        async fn analyze(&self, root_path: &str) -> Result<ProjectAnalysis, PortError> {
            Ok(ProjectAnalysis::new(
                root_path,
                true,
                true,
                Some("main".to_owned()),
                false,
                false,
                vec![],
                0,
            ))
        }

        async fn detect_stacks(
            &self,
            _root: &str,
        ) -> Result<Vec<domain::DetectedStack>, PortError> {
            Ok(Vec::new())
        }

        async fn is_writable(&self, _root_path: &str) -> Result<bool, PortError> {
            Ok(true)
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

    #[tokio::test]
    async fn a_clone_gets_its_own_folder_and_is_prepared_when_that_was_chosen() {
        for prepares in [true, false] {
            let repo = MemoryRepo(std::sync::Mutex::new(vec![]));
            let initializer = TrackingInitializer { called: AtomicBool::new(false) };
            let usual = NewProjectDefaults::default();
            let defaults = Chosen(NewProjectDefaults { prepare_after_clone: prepares, ..usual });
            let handler = CloneGitHubProjectHandler::new(
                &repo,
                &DirWorkspace,
                &MockCloner,
                &initializer,
                &MockInspector,
                &defaults,
                &FixedClock,
            );
            let query = CloneGitHubProjectQuery {
                repo: "https://github.com/org/web-shop.git".to_owned(),
                parent_dir: "/tmp/code".to_owned(),
                display_name: None,
            };
            let out = handler.handle(query).await.expect("clone");
            assert_eq!(out.project.path().as_str(), "/tmp/code/web-shop");
            assert_eq!(out.project.id().as_str(), "web_shop");
            assert_eq!(initializer.called.load(Ordering::SeqCst), prepares);
            assert_eq!(out.init_result.is_some(), prepares);
        }
    }
}
