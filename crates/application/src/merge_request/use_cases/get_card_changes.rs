//! [`GetCardChangesHandler`].

use domain::{GitBranchName, OutgoingFile};

use super::get_card_merge_request::CardMergeRequestQuery;
use crate::merge_request::ports::OutgoingBranch;
use crate::merge_request::services::{CardBranches, HostedRepository};
use crate::shared::ports::PortError;

/// What a card has that the server does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardChanges {
    /// Branch of the card.
    pub source: GitBranchName,
    /// Branch it goes to.
    pub target: GitBranchName,
    /// Commits of the branch. None when it does not exist yet.
    pub outgoing: Option<OutgoingBranch>,
    /// Files with changes that are in no commit.
    pub files: Vec<OutgoingFile>,
}

/// Tells what a card has that the server does not. It changes nothing and asks nobody.
pub struct GetCardChangesHandler<'a> {
    branches: CardBranches<'a>,
}

impl<'a> GetCardChangesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(branches: CardBranches<'a>) -> Self {
        Self { branches }
    }

    /// Runs the use case.
    pub async fn handle(&self, query: CardMergeRequestQuery) -> Result<CardChanges, PortError> {
        let own = self.branches.find(&query.project_id, &query.card_id).await?;
        let (source, target) = (own.spec.branch_name(), own.spec.base_branch());
        let HostedRepository { folder, remote, .. } = &own.repository;
        let outgoing = self.branches.host.git.outgoing(folder, remote, source, target).await?;
        let files = match &own.folder {
            Some(folder) => self.branches.changes.files(folder).await?,
            None => Vec::new(),
        };
        let (source, target) = (source.clone(), target.clone());
        Ok(CardChanges { source, target, outgoing, files })
    }
}
