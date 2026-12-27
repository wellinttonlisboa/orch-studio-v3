//! [`GetProjectHostHandler`].

use domain::{HostPerson, ProjectId};

use crate::merge_request::ports::MergeRequestHost;
use crate::merge_request::services::{HostedRepository, ProjectHost};
use crate::shared::ports::PortError;

/// How this computer enters the server.
#[derive(Debug)]
pub enum SignIn {
    /// Through the command line of the server.
    Cli(HostPerson),
    /// With a key. The server may refuse it by now.
    Key(Result<HostPerson, PortError>),
    /// Not yet.
    Missing,
}

/// The server of a project, and how this computer enters there.
#[derive(Debug)]
pub struct ProjectHostView {
    /// Where the project lives.
    pub repository: HostedRepository,
    /// How this computer enters.
    pub sign_in: SignIn,
    /// Whether the command line of the server is here.
    pub has_cli: bool,
}

/// Tells where the merge requests of a project are.
pub struct GetProjectHostHandler<'a> {
    host: ProjectHost<'a>,
    merge_requests: &'a dyn MergeRequestHost,
}

impl<'a> GetProjectHostHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(host: ProjectHost<'a>, merge_requests: &'a dyn MergeRequestHost) -> Self {
        Self { host, merge_requests }
    }

    /// Runs the use case.
    pub async fn handle(&self, project_id: &str) -> Result<ProjectHostView, PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let repository = self.host.repository(&project_id).await?;
        let server = &repository.hosted.host;
        let has_cli = self.host.cli.is_installed().await;
        let sign_in = if let Some(person) = self.host.cli.person(server).await {
            SignIn::Cli(person)
        } else if self.host.has_key(server).await? {
            let (access, _) = self.host.access(&project_id).await?;
            SignIn::Key(self.merge_requests.person(&access).await)
        } else {
            SignIn::Missing
        };
        Ok(ProjectHostView { repository, sign_in, has_cli })
    }
}
