//! [`OpenMergeRequestHandler`].

use domain::{CommitMessage, GitBranchName, MergeRequestState, NewMergeRequest};

use super::send_card_changes::AskedCommit;
use crate::merge_request::ports::MergeRequestHost;
use crate::merge_request::services::{CardBranches, HostedRepository};
use crate::shared::ports::PortError;

/// Opens the merge request of a card.
#[derive(Debug, Clone)]
pub struct OpenMergeRequestCommand {
    /// Project of the app.
    pub project_id: String,
    /// The card.
    pub card_id: String,
    /// Title.
    pub title: String,
    /// Description.
    pub description: String,
    /// Branch it goes to.
    pub target: String,
    /// Whether it is not ready yet.
    pub draft: bool,
    /// Commit to make before, with what is in none.
    pub commit: Option<AskedCommit>,
}

/// Sends the branch of a card and opens its merge request.
pub struct OpenMergeRequestHandler<'a> {
    merge_requests: &'a dyn MergeRequestHost,
    branches: CardBranches<'a>,
}

impl<'a> OpenMergeRequestHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(merge_requests: &'a dyn MergeRequestHost, branches: CardBranches<'a>) -> Self {
        Self { merge_requests, branches }
    }

    /// Runs the use case and gives the number of the merge request.
    pub async fn handle(&self, command: OpenMergeRequestCommand) -> Result<u64, PortError> {
        let own = self.branches.find(&command.project_id, &command.card_id).await?;
        self.branches.ensure_quiet(&own).await?;
        let source = own.spec.branch_name();
        let target = GitBranchName::new(command.target).map_err(PortError::rejected)?;
        let new = NewMergeRequest::new(
            &command.title,
            &command.description,
            source.clone(),
            target,
            command.draft,
        )
        .map_err(PortError::rejected)?;
        let nothing = || PortError::Refused {
            code: "merge_request.nothing_to_send",
            subject: source.as_str().to_owned(),
        };
        let HostedRepository { folder, remote, .. } = &own.repository;
        let git = self.branches.host.git;
        let outgoing = git.outgoing(folder, remote, source, new.target()).await?;
        let outgoing = outgoing.ok_or_else(nothing)?;
        if outgoing.commits == 0 && command.commit.is_none() {
            return Err(nothing());
        }
        // Before anything is sent, the server has to know the person and have no other one.
        let (access, _) = self.branches.host.access(&own.project_id).await?;
        let other = self.merge_requests.of_branch(&access, source.as_str()).await?;
        if let Some(own) = other.filter(|own| own.state == MergeRequestState::Open) {
            return Err(PortError::Refused {
                code: "merge_request.already_open",
                subject: format!("!{}", own.number),
            });
        }
        if let Some(AskedCommit { files, message }) = command.commit {
            let message = CommitMessage::new(message).map_err(PortError::rejected)?;
            self.branches.commit(&own, &files, &message).await?;
        }
        self.branches.send(&own).await?;
        self.merge_requests.open(&access, &new).await
    }
}
