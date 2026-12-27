//! [`GetIssueSourceHandler`].

use domain::{IssueSource, ProjectId, TrackerAddress};

use crate::issue::ports::IssueSourceRepository;
use crate::issue::services::TrackerKeys;
use crate::shared::ports::PortError;

/// Whether this computer can read the tracker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyState {
    /// There is a key for the address.
    Kept,
    /// No key yet.
    Missing,
    /// The address is another one since a person gave the key, as after a change that came by Git.
    AddressChanged {
        /// The one the key was given for.
        from: TrackerAddress,
    },
}

/// Where the issues come from, without asking the tracker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueSourceView {
    /// What the team chose.
    pub source: IssueSource,
    /// What this computer has.
    pub key: KeyState,
}

/// Tells where the issues of a project come from.
pub struct GetIssueSourceHandler<'a> {
    sources: &'a dyn IssueSourceRepository,
    keys: TrackerKeys<'a>,
}

impl<'a> GetIssueSourceHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(sources: &'a dyn IssueSourceRepository, keys: TrackerKeys<'a>) -> Self {
        Self { sources, keys }
    }

    /// Runs the use case.
    pub async fn handle(&self, project_id: &str) -> Result<Option<IssueSourceView>, PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let Some(source) = self.sources.load(&project_id).await? else { return Ok(None) };
        let key = if self.keys.has(&source.address).await? {
            KeyState::Kept
        } else {
            match self.sources.trusted_address(&project_id).await? {
                Some(from) if from != source.address && self.keys.has(&from).await? => {
                    KeyState::AddressChanged { from }
                }
                _ => KeyState::Missing,
            }
        };
        Ok(Some(IssueSourceView { source, key }))
    }
}
