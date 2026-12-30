//! [`SessionCopies`].

use async_trait::async_trait;
use domain::{AgentSessionId, ConflictedFile, FileChange, MergeWork, ProjectPath, SessionCopy};

use crate::shared::ports::PortError;

/// What a conversation did in its copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionCopyChanges {
    /// Each file that is not as it was in the beginning.
    pub files: Vec<FileChange>,
    /// Commits that the agent made.
    pub commits: u32,
}

/// How a copy and its project come together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyMerge {
    /// Files that need nobody, with what the conversation did in them.
    pub alone: Vec<FileChange>,
    /// Files that both sides changed in the same place.
    pub conflicts: Vec<ConflictedFile>,
}

/// Copies of a project for conversations to work in.
#[async_trait]
pub trait SessionCopies: Send + Sync {
    /// Whether the project has at least one commit, so that a copy can be made.
    async fn has_commit(&self, project: &ProjectPath) -> Result<bool, PortError>;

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

    /// Tries to bring a copy to the project as it is now, and changes nothing.
    async fn merge(
        &self,
        project: &ProjectPath,
        copy: &SessionCopy,
    ) -> Result<CopyMerge, PortError>;

    /// Takes the changes to the files of the project, all of them or none, without a commit.
    /// Refused while a conflict is open.
    async fn bring(
        &self,
        project: &ProjectPath,
        copy: &SessionCopy,
        work: &MergeWork,
    ) -> Result<(), PortError>;

    /// Removes a copy and its branch, with whatever is in them.
    async fn discard(&self, project: &ProjectPath, copy: &SessionCopy) -> Result<(), PortError>;
}
