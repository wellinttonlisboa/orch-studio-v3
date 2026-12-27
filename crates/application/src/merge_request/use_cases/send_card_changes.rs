//! [`SendCardChangesHandler`].

use domain::CommitMessage;

use crate::merge_request::services::CardBranches;
use crate::shared::ports::PortError;

/// A commit that the person asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskedCommit {
    /// Files that go in it.
    pub files: Vec<String>,
    /// Its message.
    pub message: String,
}

/// Makes a commit in the branch of a card, sends the branch, or both.
#[derive(Debug, Clone)]
pub struct SendCardChangesCommand {
    /// Project of the app.
    pub project_id: String,
    /// The card.
    pub card_id: String,
    /// The commit. None when there is nothing to put in one.
    pub commit: Option<AskedCommit>,
    /// Whether the branch goes to the server.
    pub send: bool,
}

/// Takes what is in the folder of a card to a commit and to the server.
pub struct SendCardChangesHandler<'a> {
    branches: CardBranches<'a>,
}

impl<'a> SendCardChangesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(branches: CardBranches<'a>) -> Self {
        Self { branches }
    }

    /// Runs the use case. A commit stays also when the branch cannot be sent.
    pub async fn handle(&self, command: SendCardChangesCommand) -> Result<(), PortError> {
        let own = self.branches.find(&command.project_id, &command.card_id).await?;
        self.branches.ensure_quiet(&own).await?;
        if let Some(AskedCommit { files, message }) = command.commit {
            let message = CommitMessage::new(message).map_err(PortError::rejected)?;
            self.branches.commit(&own, &files, &message).await?;
        }
        if command.send {
            self.branches.send(&own).await?;
        }
        Ok(())
    }
}
