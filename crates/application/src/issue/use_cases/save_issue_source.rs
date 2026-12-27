//! [`SaveIssueSourceHandler`].

use std::collections::BTreeMap;

use domain::{CardType, IssueSource, ProjectId, TrackedProject, TrackerAddress};

use crate::issue::ports::IssueSourceRepository;
use crate::shared::ports::PortError;

/// Chooses where the issues of a project come from.
#[derive(Debug, Clone)]
pub struct SaveIssueSourceCommand {
    /// Project of the app.
    pub project_id: String,
    /// Address of the tracker. Blank for none.
    pub address: String,
    /// Project of the tracker.
    pub project: Option<TrackedProject>,
    /// Token of the type of the card by the name of the type of the issue.
    pub card_types: Vec<(String, String)>,
}

/// Keeps where the issues of a project come from.
pub struct SaveIssueSourceHandler<'a> {
    sources: &'a dyn IssueSourceRepository,
}

impl<'a> SaveIssueSourceHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(sources: &'a dyn IssueSourceRepository) -> Self {
        Self { sources }
    }

    /// Runs the use case.
    pub async fn handle(&self, command: SaveIssueSourceCommand) -> Result<(), PortError> {
        let project_id = ProjectId::new(command.project_id).map_err(PortError::rejected)?;
        if command.address.trim().is_empty() {
            return self.sources.save(&project_id, None).await;
        }
        let address = TrackerAddress::new(&command.address).map_err(PortError::rejected)?;
        let before = self.sources.load(&project_id).await?;
        // The projects and types of a tracker mean nothing in another one.
        let same = before.is_none_or(|own| own.address == address);
        let mut card_types = BTreeMap::new();
        for (kind, token) in command.card_types {
            let own = CardType::from_str_token(&token)
                .ok_or_else(|| PortError::invalid("request.invalid_value", token))?;
            card_types.insert(kind, own);
        }
        let source = IssueSource {
            address,
            project: command.project.filter(|_| same),
            card_types: if same { card_types } else { BTreeMap::new() },
        };
        self.sources.save(&project_id, Some(&source)).await
    }
}
