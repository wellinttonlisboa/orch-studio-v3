//! [`SaveIssueKeyHandler`].

use std::fmt;

use domain::{ProjectId, TrackerAddress};

use crate::issue::ports::{IssueSourceRepository, IssueTracker, TrackerAccess, TrackerAccount};
use crate::issue::services::TrackerKeys;
use crate::shared::ports::{Clock, PortError};
use crate::vault::ports::{SecretMetadataRepository, SecretStorePort};
use crate::vault::use_cases::{UpsertSecretHandler, UpsertSecretQuery};

/// Gives the key of the person for the tracker of a project.
#[derive(Clone)]
pub struct SaveIssueKeyCommand {
    /// Project of the app.
    pub project_id: String,
    /// The address that the person saw. One that changed meanwhile is refused.
    pub address: String,
    /// The key. None to use, with the new address, the key given for the one before.
    pub key: Option<String>,
}

impl fmt::Debug for SaveIssueKeyCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SaveIssueKeyCommand")
            .field("project_id", &self.project_id)
            .field("address", &self.address)
            .field("key", &self.key.as_ref().map(|_| "[REDACTED]"))
            .finish()
    }
}

/// Tries a key and keeps it in the vault only if the tracker takes it.
pub struct SaveIssueKeyHandler<'a> {
    sources: &'a dyn IssueSourceRepository,
    tracker: &'a dyn IssueTracker,
    keys: TrackerKeys<'a>,
    store: &'a dyn SecretStorePort,
    metadata: &'a dyn SecretMetadataRepository,
    clock: &'a dyn Clock,
}

impl<'a> SaveIssueKeyHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        sources: &'a dyn IssueSourceRepository,
        tracker: &'a dyn IssueTracker,
        store: &'a dyn SecretStorePort,
        metadata: &'a dyn SecretMetadataRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        let keys = TrackerKeys::new(sources, store, metadata);
        Self { sources, tracker, keys, store, metadata, clock }
    }

    /// Runs the use case.
    pub async fn handle(&self, command: SaveIssueKeyCommand) -> Result<TrackerAccount, PortError> {
        let project_id = ProjectId::new(command.project_id).map_err(PortError::rejected)?;
        let seen = TrackerAddress::new(&command.address).map_err(PortError::rejected)?;
        let address = self.keys.source(&project_id).await?.address;
        if seen != address {
            let subject = address.host().to_owned();
            return Err(PortError::Refused { code: "issue.address_changed", subject });
        }
        let key = match command.key {
            Some(key) => key.trim().to_owned(),
            None => match self.sources.trusted_address(&project_id).await? {
                Some(before) => self.keys.access(&before).await?.key,
                None => String::new(),
            },
        };
        if key.is_empty() || !key.chars().all(|c| c.is_ascii_graphic()) {
            return Err(PortError::invalid("issue.invalid_key", ""));
        }
        let access = TrackerAccess { address, key };
        let account = self.tracker.account(&access).await?;
        let place = access.address.key_place();
        UpsertSecretHandler::new(self.store, self.metadata, self.clock)
            .handle(UpsertSecretQuery {
                scope: place.scope().clone(),
                key: place.key().clone(),
                label: format!("Redmine · {}", access.address.host()),
                description: None,
                allowed_agent_profile_slugs: Vec::new(),
                value: Some(access.key.into_bytes()),
            })
            .await?;
        self.sources.trust_address(&project_id, &access.address).await?;
        Ok(account)
    }
}
