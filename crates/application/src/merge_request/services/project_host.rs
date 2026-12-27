//! [`ProjectHost`].

use domain::{CodeHost, HostedProject, ProjectId, ProjectPath};

use crate::git::ports::GitWorkspaceInspector;
use crate::merge_request::ports::{BranchGit, HostAccess, HostCli, HostLogin};
use crate::project::ports::{ProjectConfigReader, ProjectRepository};
use crate::shared::ports::PortError;
use crate::vault::ports::{SecretMetadataRepository, SecretStorePort};

/// The repository of a project, here and on the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostedRepository {
    /// Folder of the project.
    pub folder: String,
    /// Name of the remote.
    pub remote: String,
    /// The project on the server.
    pub hosted: HostedProject,
}

/// Finds the server of a project, from its remote, and how to enter there. The command line of the
/// server comes first. A key only goes to the server it was given for.
#[derive(Clone, Copy)]
pub struct ProjectHost<'a> {
    /// Projects.
    pub projects: &'a dyn ProjectRepository,
    /// Settings of Git.
    pub config: &'a dyn ProjectConfigReader,
    /// Repositories.
    pub inspector: &'a dyn GitWorkspaceInspector,
    /// Remotes.
    pub git: &'a dyn BranchGit,
    /// Command line of the server.
    pub cli: &'a dyn HostCli,
    /// Keys.
    pub store: &'a dyn SecretStorePort,
    /// Which keys there are.
    pub metadata: &'a dyn SecretMetadataRepository,
}

impl ProjectHost<'_> {
    /// Where the project lives.
    pub async fn repository(&self, project_id: &ProjectId) -> Result<HostedRepository, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let root = ProjectPath::new(project.path().as_str()).map_err(PortError::rejected)?;
        let no_remote = |remote: String| PortError::Refused {
            code: "merge_request.no_remote",
            subject: remote,
        };
        let repository = self.inspector.inspect(&root).await?;
        if !repository.has_git() {
            return Err(no_remote(String::new()));
        }
        let policy = self.config.read(&root).await?.git_policy(&repository)?;
        let remote = policy.default_remote().to_owned();
        let folder = root.as_str().to_owned();
        let address = self.git.remote_address(&folder, &remote).await?;
        let address = address.ok_or_else(|| no_remote(remote.clone()))?;
        let hosted = HostedProject::from_remote(&address).map_err(PortError::rejected)?;
        Ok(HostedRepository { folder, remote, hosted })
    }

    /// Whether there is a key for a server. Does not open the vault.
    pub async fn has_key(&self, host: &CodeHost) -> Result<bool, PortError> {
        let place = host.key_place();
        Ok(self.metadata.find(place.scope(), place.key()).await?.is_some())
    }

    /// Access to the server of a project.
    pub async fn access(
        &self,
        project_id: &ProjectId,
    ) -> Result<(HostAccess, HostedRepository), PortError> {
        let repository = self.repository(project_id).await?;
        let host = &repository.hosted.host;
        let login = if self.cli.person(host).await.is_some() {
            HostLogin::Cli
        } else {
            let missing = || PortError::Refused {
                code: "merge_request.not_connected",
                subject: host.name().to_owned(),
            };
            if !self.has_key(host).await? {
                return Err(missing());
            }
            let key = self.store.get(&host.key_place()).await?.ok_or_else(missing)?;
            HostLogin::Key(String::from_utf8(key).map_err(|_| missing())?)
        };
        Ok((HostAccess { project: repository.hosted.clone(), login }, repository))
    }
}
