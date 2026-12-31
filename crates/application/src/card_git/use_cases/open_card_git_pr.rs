//! [`OpenCardGitPrHandler`].

use domain::ActivityEventKind;

use crate::activity::ports::ActivitySink;
use crate::card_git::resolve_card_git_folder::CardGitFolders;
use crate::merge_request::use_cases::{OpenMergeRequestCommand, OpenMergeRequestHandler};
use crate::shared::ports::PortError;

/// Open a pull request for the card branch.
pub struct OpenCardGitPrCommand {
    /// Project.
    pub project_id: String,
    /// Card.
    pub card_id: String,
    /// Title.
    pub title: String,
    /// Description.
    pub description: String,
    /// Draft.
    pub draft: bool,
}

/// Result of opening a pull request.
pub struct OpenCardGitPrOutput {
    /// Number on the host.
    pub number: u64,
}

/// Pushes the card branch and opens its pull request through the existing host integration.
pub struct OpenCardGitPrHandler<'a> {
    folders: CardGitFolders<'a>,
    open: OpenMergeRequestHandler<'a>,
    activity: &'a dyn ActivitySink,
}

impl<'a> OpenCardGitPrHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        folders: CardGitFolders<'a>,
        open: OpenMergeRequestHandler<'a>,
        activity: &'a dyn ActivitySink,
    ) -> Self {
        Self { folders, open, activity }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        command: OpenCardGitPrCommand,
    ) -> Result<OpenCardGitPrOutput, PortError> {
        let folder = self.folders.open(&command.project_id, &command.card_id).await?;
        let number = self
            .open
            .handle(OpenMergeRequestCommand {
                project_id: command.project_id,
                card_id: command.card_id,
                title: command.title,
                description: command.description,
                target: folder.spec.base_branch().as_str().to_owned(),
                draft: command.draft,
                commit: None,
            })
            .await?;
        let _ = self.activity.tell(ActivityEventKind::CardGitPrOpened).await;
        let _ = self.activity.tell(ActivityEventKind::CardGitStatusChanged).await;
        Ok(OpenCardGitPrOutput { number })
    }
}
