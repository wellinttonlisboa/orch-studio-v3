//! [`ReadCardChangeHandler`].

use domain::FileDiff;

use crate::merge_request::services::CardBranches;
use crate::shared::ports::PortError;

/// Opens a file that changed in the folder of a card.
#[derive(Debug, Clone)]
pub struct ReadCardChangeQuery {
    /// Project of the app.
    pub project_id: String,
    /// The card.
    pub card_id: String,
    /// The file, as the list of changes names it.
    pub path: String,
}

/// Shows what changed in a file and is in no commit.
pub struct ReadCardChangeHandler<'a> {
    branches: CardBranches<'a>,
}

impl<'a> ReadCardChangeHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(branches: CardBranches<'a>) -> Self {
        Self { branches }
    }

    /// Runs the use case.
    pub async fn handle(&self, query: ReadCardChangeQuery) -> Result<FileDiff, PortError> {
        let own = self.branches.find(&query.project_id, &query.card_id).await?;
        let folder = own.open_folder()?;
        // Only a file of the list: a path could lead anywhere.
        let files = self.branches.changes.files(folder).await?;
        let file = files.iter().find(|own| own.path == query.path);
        let file =
            file.ok_or_else(|| PortError::invalid("merge_request.file_not_changed", query.path))?;
        self.branches.changes.lines(folder, file).await
    }
}
