//! Registered projects, their files, and git.

use super::Runtime;
use super::foundation::Foundation;
use application::git::ports::{GitIdentity, GitRepository, GitWorkspaceInspector};
use application::project::ports::{
    AdditionalRootRepository, GitChoicesRepository, GitRepositoryCloner, NewProjectDefaultsStore,
    ProjectConfigReader, ProjectInitializer, ProjectRepairer, ProjectRepository, ProjectWorkspace,
    TrustedCommands, WorkspaceInspector,
};
use application::project_action::ports::ProjectActionRepository;
use application::project_files::ports::{ProjectFileFinder, ProjectFileLister, ProjectFileReader};
use application::shared::ports::PortError;
use infrastructure::git::{CliGitIdentity, CliGitRepository, CliGitWorkspaceInspector};
use infrastructure::project::persistence::SqliteProjectRepository;
use infrastructure::project::{
    CliGitRepositoryCloner, FileGitChoicesRepository, FileNewProjectDefaultsStore,
    FsAdditionalRootRepository, FsProjectConfigReader, FsProjectInitializer, FsWorkspaceInspector,
    LocalProjectWorkspace, ProjectFiles, SqliteTrustedCommands, move_team_settings,
};
use infrastructure::project_action::FileProjectActionRepository;
use infrastructure::project_files::{
    FsProjectFileLister, FsProjectFileReader, GitProjectFileFinder,
};
use std::sync::Arc;

/// Registered projects, their files, and git.
pub(super) struct ProjectPorts {
    pub(super) projects: Arc<dyn ProjectRepository>,
    pub(super) workspace: Arc<dyn ProjectWorkspace>,
    pub(super) workspace_inspector: Arc<dyn WorkspaceInspector>,
    pub(super) project_repairer: Arc<dyn ProjectRepairer>,
    pub(super) project_initializer: Arc<dyn ProjectInitializer>,
    pub(super) git_repository_cloner: Arc<dyn GitRepositoryCloner>,
    pub(super) git_identity: Arc<dyn GitIdentity>,
    pub(super) git_workspace_inspector: Arc<dyn GitWorkspaceInspector>,
    pub(super) project_config_reader: Arc<dyn ProjectConfigReader>,
    pub(super) git_choices: Arc<dyn GitChoicesRepository>,
    pub(super) new_project_defaults: Arc<dyn NewProjectDefaultsStore>,
    pub(super) files: ProjectFiles,
    pub(super) trusted_commands: Arc<dyn TrustedCommands>,
    pub(super) actions: Arc<dyn ProjectActionRepository>,
    pub(super) git: Arc<dyn GitRepository>,
    pub(super) additional_roots: Arc<dyn AdditionalRootRepository>,
    pub(super) project_file_lister: Arc<dyn ProjectFileLister>,
    pub(super) project_file_reader: Arc<dyn ProjectFileReader>,
    pub(super) project_file_finder: Arc<dyn ProjectFileFinder>,
}

impl ProjectPorts {
    pub(super) async fn wire(base: &Foundation) -> Result<Self, PortError> {
        let projects: Arc<dyn ProjectRepository> =
            Arc::new(SqliteProjectRepository::new(base.database.clone()));
        let additional_roots: Arc<dyn AdditionalRootRepository> =
            Arc::new(FsAdditionalRootRepository);
        let project_file_lister: Arc<dyn ProjectFileLister> = Arc::new(FsProjectFileLister::new());
        let project_file_reader: Arc<dyn ProjectFileReader> = Arc::new(FsProjectFileReader::new());
        let git_workspace_inspector: Arc<dyn GitWorkspaceInspector> =
            Arc::new(CliGitWorkspaceInspector);
        let workspace_inspector: Arc<dyn WorkspaceInspector> = Arc::new(FsWorkspaceInspector);
        let git_choices: Arc<dyn GitChoicesRepository> =
            Arc::new(FileGitChoicesRepository::new(base.config_dir.clone()));
        let files = ProjectFiles::new(Arc::clone(&projects));
        let trusted_commands: Arc<dyn TrustedCommands> =
            Arc::new(SqliteTrustedCommands::new(base.database.clone()));
        let moving = move_team_settings(&base.database, &*projects, &files, &*trusted_commands);
        moving.await?;
        let project_config_reader: Arc<dyn ProjectConfigReader> =
            Arc::new(FsProjectConfigReader::new(Arc::clone(&git_choices)));
        let workspace: Arc<dyn ProjectWorkspace> = Arc::new(LocalProjectWorkspace);
        let project_repairer: Arc<dyn ProjectRepairer> = Arc::new(FsProjectInitializer);
        let project_initializer: Arc<dyn ProjectInitializer> = Arc::new(FsProjectInitializer);
        let git_repository_cloner: Arc<dyn GitRepositoryCloner> = Arc::new(CliGitRepositoryCloner);
        let git: Arc<dyn GitRepository> = Arc::new(CliGitRepository);
        let actions: Arc<dyn ProjectActionRepository> = Arc::new(FileProjectActionRepository::new(
            files.clone(),
            Arc::clone(&trusted_commands),
            &base.config_dir,
        ));
        Ok(Self {
            actions,
            projects,
            workspace,
            workspace_inspector,
            project_repairer,
            project_initializer,
            git_repository_cloner,
            git_identity: Arc::new(CliGitIdentity),
            git_workspace_inspector,
            project_config_reader,
            git_choices,
            new_project_defaults: Arc::new(FileNewProjectDefaultsStore::new(&base.config_dir)),
            files,
            trusted_commands,
            git,
            additional_roots,
            project_file_lister,
            project_file_reader,
            project_file_finder: Arc::new(GitProjectFileFinder),
        })
    }
}

impl Runtime {
    /// Who signs the commits of this computer.
    #[must_use]
    pub fn git_identity(&self) -> &dyn GitIdentity {
        self.project.git_identity.as_ref()
    }

    /// What is done with new projects.
    #[must_use]
    pub fn new_project_defaults(&self) -> &dyn NewProjectDefaultsStore {
        self.project.new_project_defaults.as_ref()
    }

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

    /// Writes one thing that a project misses.
    #[must_use]
    pub fn project_repairer(&self) -> &dyn ProjectRepairer {
        self.project.project_repairer.as_ref()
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

    /// What was chosen about Git.
    #[must_use]
    pub fn git_choices(&self) -> &dyn GitChoicesRepository {
        self.project.git_choices.as_ref()
    }

    /// Commands of the repositories that may run on this computer.
    #[must_use]
    pub fn trusted_commands(&self) -> &dyn TrustedCommands {
        self.project.trusted_commands.as_ref()
    }

    /// Commands of the projects that a person runs with one click.
    #[must_use]
    pub fn project_actions(&self) -> &dyn ProjectActionRepository {
        self.project.actions.as_ref()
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

    /// Finds files anywhere in a project.
    #[must_use]
    pub fn project_file_finder(&self) -> &dyn ProjectFileFinder {
        self.project.project_file_finder.as_ref()
    }

    /// Project file preview reader.
    #[must_use]
    pub fn project_file_reader(&self) -> &dyn ProjectFileReader {
        self.project.project_file_reader.as_ref()
    }
}
