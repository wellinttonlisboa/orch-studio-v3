//! [`FolderChanges`].

use domain::{CommitMessage, FileDiff, OutgoingFile};

use crate::shared::ports::PortError;

/// What changed in the folder of a card and is in no commit.
#[async_trait::async_trait]
pub trait FolderChanges: Send + Sync {
    /// The files, by path. The ones that Git ignores are not there.
    async fn files(&self, folder: &str) -> Result<Vec<OutgoingFile>, PortError>;

    /// What changed in one of them.
    async fn lines(&self, folder: &str, file: &OutgoingFile) -> Result<FileDiff, PortError>;

    /// Makes a commit of these files alone, in the name of the person. The checks of the
    /// repository may refuse it.
    async fn commit(
        &self,
        folder: &str,
        files: &[OutgoingFile],
        message: &CommitMessage,
    ) -> Result<(), PortError>;
}
