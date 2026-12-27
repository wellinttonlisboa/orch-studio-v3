//! [`SaveHostKeyHandler`].

use std::fmt;

use domain::{HostPerson, ProjectId};

use crate::merge_request::ports::{HostAccess, HostLogin, MergeRequestHost};
use crate::merge_request::services::ProjectHost;
use crate::shared::ports::{Clock, PortError};
use crate::vault::use_cases::{UpsertSecretHandler, UpsertSecretQuery};

/// Gives the key of the person for the server of a project.
#[derive(Clone)]
pub struct SaveHostKeyCommand {
    /// Project of the app.
    pub project_id: String,
    /// The server that the person saw. One that changed meanwhile is refused.
    pub host: String,
    /// The key.
    pub key: String,
}

impl fmt::Debug for SaveHostKeyCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SaveHostKeyCommand")
            .field("project_id", &self.project_id)
            .field("host", &self.host)
            .field("key", &"[REDACTED]")
            .finish()
    }
}

/// Tries a key and keeps it in the vault only if the server takes it.
pub struct SaveHostKeyHandler<'a> {
    host: ProjectHost<'a>,
    merge_requests: &'a dyn MergeRequestHost,
    clock: &'a dyn Clock,
}

impl<'a> SaveHostKeyHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        host: ProjectHost<'a>,
        merge_requests: &'a dyn MergeRequestHost,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { host, merge_requests, clock }
    }

    /// Runs the use case.
    pub async fn handle(&self, command: SaveHostKeyCommand) -> Result<HostPerson, PortError> {
        let project_id = ProjectId::new(command.project_id).map_err(PortError::rejected)?;
        let project = self.host.repository(&project_id).await?.hosted;
        let place = project.host.key_place();
        let name = project.host.name().to_owned();
        if command.host != project.host.to_string() {
            return Err(PortError::Refused {
                code: "merge_request.address_changed",
                subject: name,
            });
        }
        let key = command.key.trim().to_owned();
        if key.is_empty() || !key.chars().all(|c| c.is_ascii_graphic()) {
            return Err(PortError::invalid("merge_request.invalid_key", ""));
        }
        let access = HostAccess { project, login: HostLogin::Key(key.clone()) };
        let person = self.merge_requests.person(&access).await?;
        UpsertSecretHandler::new(self.host.store, self.host.metadata, self.clock)
            .handle(UpsertSecretQuery {
                scope: place.scope().clone(),
                key: place.key().clone(),
                label: format!("GitLab · {name}"),
                description: None,
                allowed_agent_profile_slugs: Vec::new(),
                value: Some(key.into_bytes()),
            })
            .await?;
        Ok(person)
    }
}
