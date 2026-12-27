//! [`BranchGit`].

use domain::GitBranchName;

use crate::shared::ports::PortError;

/// What a branch has that the server may not have yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutgoingBranch {
    /// Commits that the other branch does not have.
    pub commits: u32,
    /// Of these, the ones that were never sent.
    pub to_send: u32,
}

/// Branches of a project, for the ones that become merge requests.
#[async_trait::async_trait]
pub trait BranchGit: Send + Sync {
    /// Address of a remote. None when there is no such remote.
    async fn remote_address(&self, folder: &str, remote: &str)
    -> Result<Option<String>, PortError>;

    /// Branch that a folder has. None without one, or without the folder.
    async fn current_branch(&self, folder: &str) -> Option<String>;

    /// Compares a branch with the one it goes to. None when the branch does not exist here.
    async fn outgoing(
        &self,
        folder: &str,
        remote: &str,
        branch: &GitBranchName,
        target: &GitBranchName,
    ) -> Result<Option<OutgoingBranch>, PortError>;

    /// Sends a branch. It never overwrites what is there.
    async fn send(
        &self,
        folder: &str,
        remote: &str,
        branch: &GitBranchName,
    ) -> Result<(), PortError>;
}
