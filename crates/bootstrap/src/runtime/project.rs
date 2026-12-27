//! Registered projects, their files, and git.

use super::Runtime;
use super::foundation::Foundation;
use application::git::ports::{GitRepository, GitWorkspaceInspector};
use application::project::ports::{
    AdditionalRootRepository, GitRepositoryCloner, ProjectConfigReader, ProjectGitPolicyWriter,
    ProjectInitializer, ProjectRepository, ProjectWorkspace, WorkspaceInspector,
};
use application::project_files::ports::{ProjectFileLister, ProjectFileReader};
use infrastructure::git::{CliGitRepository, CliGitWorkspaceInspector};
use infrastructure::project::persistence::SqliteProjectRepository;
use infrastructure::project::{
    CliGitRepositoryCloner, FsAdditionalRootRepository, FsProjectConfigReader,
    FsProjectGitPolicyWriter, FsProjectInitializer, FsWorkspaceInspector, LocalProjectWorkspace,
};
use infrastructure::project_files::{FsProjectFileLister, FsProjectFileReader};
use std::sync::Arc;

/// Registered projects, their files, and git.
pub(super) struct ProjectPorts {
    pub(super) projects: Arc<dyn ProjectRepository>,
    pub(super) workspace: Arc<dyn ProjectWorkspace>,
    pub(super) workspace_inspector: Arc<dyn WorkspaceInspector>,
    pub(super) project_initializer: Arc<dyn ProjectInitializer>,
    pub(super) git_repository_cloner: Arc<dyn GitRepositoryCloner>,
    pub(super) git_workspace_inspector: Arc<dyn GitWorkspaceInspector>,
    pub(super) project_config_reader: Arc<dyn ProjectConfigReader>,
    pub(super) project_git_policy_writer: Arc<dyn ProjectGitPolicyWriter>,
    pub(super) git: Arc<dyn GitRepository>,
    pub(super) additional_roots: Arc<dyn AdditionalRootRepository>,
    pub(super) project_file_lister: Arc<dyn ProjectFileLister>,
    pub(super) project_file_reader: Arc<dyn ProjectFileReader>,
}

impl ProjectPorts {
    pub(super) fn wire(base: &Foundation) -> Self {
        let projects: Arc<dyn ProjectRepository> =
            Arc::new(SqliteProjectRepository::new(base.database.clone()));
        let additional_roots: Arc<dyn AdditionalRootRepository> =
            Arc::new(FsAdditionalRootRepository);
        let project_file_lister: Arc<dyn ProjectFileLister> = Arc::new(FsProjectFileLister::new());
        let project_file_reader: Arc<dyn ProjectFileReader> = Arc::new(FsProjectFileReader::new());
        let git_workspace_inspector: Arc<dyn GitWorkspaceInspector> =
            Arc::new(CliGitWorkspaceInspector);
        let workspace_inspector: Arc<dyn WorkspaceInspector> = Arc::new(FsWorkspaceInspector);
        let project_config_reader: Arc<dyn ProjectConfigReader> = Arc::new(FsProjectConfigReader);
        let workspace: Arc<dyn ProjectWorkspace> = Arc::new(LocalProjectWorkspace);
        let project_initializer: Arc<dyn ProjectInitializer> =
            Arc::new(FsProjectInitializer::new(Arc::clone(&git_workspace_inspector)));
        let git_repository_cloner: Arc<dyn GitRepositoryCloner> = Arc::new(CliGitRepositoryCloner);
        let project_git_policy_writer: Arc<dyn ProjectGitPolicyWriter> =
            Arc::new(FsProjectGitPolicyWriter);
        let git: Arc<dyn GitRepository> = Arc::new(CliGitRepository);
        Self {
            projects,
            workspace,
            workspace_inspector,
            project_initializer,
            git_repository_cloner,
            git_workspace_inspector,
            project_config_reader,
            project_git_policy_writer,
            git,
            additional_roots,
            project_file_lister,
            project_file_reader,
        }
    }
}

impl Runtime {
    /// Project repository port.
    #[must_use]
    pub fn projects(&self) -> &dyn ProjectRepository {
        self.project.projects.as_ref()
    }

    /// Shared project repository handle for parallel hub assembly.
    #[must_use]
    pub fn projects_arc(&self) -> Arc<dyn ProjectRepository> {
        Arc::clone(&self.project.projects)
    }

    /// Project workspace checks.
    #[must_use]
    pub fn workspace(&self) -> &dyn ProjectWorkspace {
        self.project.workspace.as_ref()
    }

    /// Read-only workspace inspector.
    #[must_use]
    pub fn workspace_inspector(&self) -> &dyn WorkspaceInspector {
        self.project.workspace_inspector.as_ref()
    }

    /// Shared workspace inspector handle for parallel hub assembly.
    #[must_use]
    pub fn workspace_inspector_arc(&self) -> Arc<dyn WorkspaceInspector> {
        Arc::clone(&self.project.workspace_inspector)
    }

    /// Project workspace initializer.
    #[must_use]
    pub fn project_initializer(&self) -> &dyn ProjectInitializer {
        self.project.project_initializer.as_ref()
    }

    /// GitHub repository cloner.
    #[must_use]
    pub fn git_repository_cloner(&self) -> &dyn GitRepositoryCloner {
        self.project.git_repository_cloner.as_ref()
    }

    /// Git repository port.
    #[must_use]
    pub fn git(&self) -> &dyn GitRepository {
        self.project.git.as_ref()
    }

    /// Git workspace inspection for hub and doctor.
    #[must_use]
    pub fn git_workspace_inspector(&self) -> &dyn GitWorkspaceInspector {
        self.project.git_workspace_inspector.as_ref()
    }

    /// Shared git workspace inspector handle for parallel hub assembly.
    #[must_use]
    pub fn git_workspace_inspector_arc(&self) -> Arc<dyn GitWorkspaceInspector> {
        Arc::clone(&self.project.git_workspace_inspector)
    }

    /// `.code/project.toml` reader.
    #[must_use]
    pub fn project_config_reader(&self) -> &dyn ProjectConfigReader {
        self.project.project_config_reader.as_ref()
    }

    /// Shared Code Studio config reader handle for parallel hub assembly.
    #[must_use]
    pub fn project_config_reader_arc(&self) -> Arc<dyn ProjectConfigReader> {
        Arc::clone(&self.project.project_config_reader)
    }

    /// `.code/project.toml` git policy writer.
    #[must_use]
    pub fn project_git_policy_writer(&self) -> &dyn ProjectGitPolicyWriter {
        self.project.project_git_policy_writer.as_ref()
    }

    /// Additional workspace roots repository.
    #[must_use]
    pub fn additional_roots(&self) -> &dyn AdditionalRootRepository {
        self.project.additional_roots.as_ref()
    }

    /// Project file directory lister.
    #[must_use]
    pub fn project_file_lister(&self) -> &dyn ProjectFileLister {
        self.project.project_file_lister.as_ref()
    }

    /// Project file preview reader.
    #[must_use]
    pub fn project_file_reader(&self) -> &dyn ProjectFileReader {
        self.project.project_file_reader.as_ref()
    }
}
