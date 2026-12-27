//! [`TrackerKeys`].

use domain::{IssueSource, ProjectId, TrackedProject, TrackerAddress};

use crate::issue::ports::{IssueSourceRepository, TrackerAccess};
use crate::shared::ports::PortError;
use crate::vault::ports::{SecretMetadataRepository, SecretStorePort};

/// Finds the key of the person for a tracker. A key only goes to the address it was given for.
#[derive(Clone, Copy)]
pub struct TrackerKeys<'a> {
    sources: &'a dyn IssueSourceRepository,
    store: &'a dyn SecretStorePort,
    metadata: &'a dyn SecretMetadataRepository,
}

impl<'a> TrackerKeys<'a> {
    /// Creates the service.
    #[must_use]
    pub const fn new(
        sources: &'a dyn IssueSourceRepository,
        store: &'a dyn SecretStorePort,
        metadata: &'a dyn SecretMetadataRepository,
    ) -> Self {
        Self { sources, store, metadata }
    }

    /// Whether there is a key for an address. Does not open the vault.
    pub async fn has(&self, address: &TrackerAddress) -> Result<bool, PortError> {
        let place = address.key_place();
        Ok(self.metadata.find(place.scope(), place.key()).await?.is_some())
    }

    /// Access to an address.
    pub async fn access(&self, address: &TrackerAddress) -> Result<TrackerAccess, PortError> {
        let missing =
            || PortError::Refused { code: "issue.missing_key", subject: address.host().to_owned() };
        if !self.has(address).await? {
            return Err(missing());
        }
        let key = self.store.get(&address.key_place()).await?.ok_or_else(missing)?;
        let key = String::from_utf8(key).map_err(|_| missing())?;
        Ok(TrackerAccess { address: address.clone(), key })
    }

    /// Where the issues of a project come from.
    pub async fn source(&self, project_id: &ProjectId) -> Result<IssueSource, PortError> {
        self.sources
            .load(project_id)
            .await?
            .ok_or(PortError::Refused { code: "issue.not_connected", subject: String::new() })
    }

    /// Everything that a list needs.
    pub async fn project(
        &self,
        project_id: &ProjectId,
    ) -> Result<(TrackerAccess, IssueSource, TrackedProject), PortError> {
        let source = self.source(project_id).await?;
        let project = source
            .project
            .clone()
            .ok_or(PortError::Refused { code: "issue.not_connected", subject: String::new() })?;
        Ok((self.access(&source.address).await?, source, project))
    }
}
