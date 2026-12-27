//! [`SessionCopies`].

use async_trait::async_trait;
use domain::{AgentSessionId, FileChange, ProjectPath, SessionCopy};

use crate::shared::ports::PortError;

/// What a conversation did in its copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionCopyChanges {
    /// Each file that is not as it was in the beginning.
    pub files: Vec<FileChange>,
    /// Commits that the agent made.
    pub commits: u32,
}

/// Copies of a project for conversations to work in.
#[async_trait]
pub trait SessionCopies: Send + Sync {
    /// Makes a copy from the last commit of the project. What has no commit stays out.
    async fn create(
        &self,
        project: &ProjectPath,
        id: &AgentSessionId,
        title: &str,
    ) -> Result<SessionCopy, PortError>;

    /// What changed in a copy since it was made.
    async fn changes(
        &self,
        project: &ProjectPath,
        copy: &SessionCopy,
    ) -> Result<SessionCopyChanges, PortError>;

    /// Takes the changes to the files of the project, all of them or none, without a commit.
    async fn bring(&self, project: &ProjectPath, copy: &SessionCopy) -> Result<(), PortError>;

    /// Removes a copy and its branch, with whatever is in them.
    async fn discard(&self, project: &ProjectPath, copy: &SessionCopy) -> Result<(), PortError>;
}
