//! [`BranchGit`].

use domain::GitBranchName;

use crate::shared::ports::PortError;

/// What a branch has that the server may not have yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutgoingBranch {
    /// Commits that the other branch does not have.
    pub commits: u32,
    /// The ones that were never sent.
    pub to_send: u32,
    /// The ones that the same branch has on the server and not here, as far as is known.
    pub to_bring: u32,
}

/// Branches of a project, for the ones that become merge requests.
#[async_trait::async_trait]
pub trait BranchGit: Send + Sync {
    /// Address of a remote. None when there is no such remote.
    async fn remote_address(&self, folder: &str, remote: &str)
    -> Result<Option<String>, PortError>;

    /// Compares a branch with the one it goes to. None when the branch does not exist here.
    async fn outgoing(
        &self,
        folder: &str,
        remote: &str,
        branch: &GitBranchName,
        target: &GitBranchName,
    ) -> Result<Option<OutgoingBranch>, PortError>;

    /// Sends a branch. It never overwrites what is there: it is refused when the branch changed.
    async fn send(
        &self,
        folder: &str,
        remote: &str,
        branch: &GitBranchName,
    ) -> Result<(), PortError>;

    /// Joins what the same branch has on the server with what is in the folder. A conflict leaves
    /// everything as it was.
    async fn bring(
        &self,
        folder: &str,
        remote: &str,
        branch: &GitBranchName,
    ) -> Result<(), PortError>;
}
