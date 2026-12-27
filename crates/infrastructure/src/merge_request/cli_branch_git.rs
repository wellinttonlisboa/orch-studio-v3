//! [`CliBranchGit`].

use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use application::merge_request::ports::{BranchGit, OutgoingBranch};
use application::shared::ports::PortError;
use domain::GitBranchName;
use tokio::process::Command;
use tokio::time::timeout;

use crate::worktree::{CliCardWorktreeGit, validate_remote_name};

/// The checks that a repository runs before a push may take a while.
const LIMIT: Duration = Duration::from_mins(5);

/// Reads and sends branches with the `git` of the person, and so with their credentials.
#[derive(Debug, Default, Clone, Copy)]
pub struct CliBranchGit;

async fn run_git(folder: &Path, args: &[&str]) -> Result<String, PortError> {
    CliCardWorktreeGit::run_git_public(folder, args).await
}

async fn count(folder: &Path, args: &[&str]) -> Result<u32, PortError> {
    let own = [&["rev-list", "--count"], args].concat();
    run_git(folder, &own).await?.parse().map_err(|_| PortError::Git("odd count".to_owned()))
}

async fn exists(folder: &Path, reference: &str) -> bool {
    run_git(folder, &["rev-parse", "--verify", "--quiet", reference]).await.is_ok()
}

#[async_trait::async_trait]
impl BranchGit for CliBranchGit {
    async fn remote_address(
        &self,
        folder: &str,
        remote: &str,
    ) -> Result<Option<String>, PortError> {
        validate_remote_name(remote)?;
        Ok(run_git(Path::new(folder), &["remote", "get-url", remote]).await.ok())
    }

    async fn current_branch(&self, folder: &str) -> Option<String> {
        let folder = Path::new(folder);
        // Git would look at the folders above for one that is not there.
        if !folder.join(".git").exists() {
            return None;
        }
        run_git(folder, &["symbolic-ref", "--short", "--quiet", "HEAD"]).await.ok()
    }

    async fn outgoing(
        &self,
        folder: &str,
        remote: &str,
        branch: &GitBranchName,
        target: &GitBranchName,
    ) -> Result<Option<OutgoingBranch>, PortError> {
        validate_remote_name(remote)?;
        let folder = Path::new(folder);
        let own = format!("refs/heads/{}", branch.as_str());
        if !exists(folder, &own).await {
            return Ok(None);
        }
        let sent = format!("--remotes={remote}");
        let to_send = count(folder, &[&own, "--not", &sent]).await?;
        let there = format!("refs/remotes/{remote}/{}", target.as_str());
        let here = format!("refs/heads/{}", target.as_str());
        let commits = if exists(folder, &there).await {
            count(folder, &[&own, "--not", &there]).await?
        } else if exists(folder, &here).await {
            count(folder, &[&own, "--not", &here]).await?
        } else {
            to_send
        };
        Ok(Some(OutgoingBranch { commits, to_send: to_send.min(commits) }))
    }

    async fn send(
        &self,
        folder: &str,
        remote: &str,
        branch: &GitBranchName,
    ) -> Result<(), PortError> {
        validate_remote_name(remote)?;
        let own = format!("refs/heads/{0}:refs/heads/{0}", branch.as_str());
        let push = Command::new("git")
            .args(["push", "--set-upstream", remote, &own])
            .current_dir(folder)
            // Nobody is there to answer.
            .env("GIT_TERMINAL_PROMPT", "0")
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .output();
        let output = timeout(LIMIT, push)
            .await
            .map_err(|_| PortError::Git("git push took too long".to_owned()))?
            .map_err(|error| PortError::Git(format!("spawn git: {error}")))?;
        if output.status.success() {
            return Ok(());
        }
        Err(PortError::Git(String::from_utf8_lossy(&output.stderr).trim().to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command as StdCommand;

    use super::*;

    fn git(folder: &Path, args: &[&str]) {
        let own = ["-c", "user.name=a", "-c", "user.email=a@b", "-c", "commit.gpgsign=false"];
        let done = StdCommand::new("git").args(own).args(args).current_dir(folder).output();
        assert!(done.expect("git").status.success(), "{args:?}");
    }

    #[tokio::test]
    async fn a_branch_is_compared_and_sent_without_overwriting() {
        let dir = tempfile::tempdir().expect("folder");
        let (server, here) = (dir.path().join("server.git"), dir.path().join("here"));
        git(dir.path(), &["init", "--bare", "-b", "main", "server.git"]);
        git(dir.path(), &["clone", "-q", "server.git", "here"]);
        git(&here, &["checkout", "-q", "-B", "main"]);
        git(&here, &["commit", "-q", "--allow-empty", "-m", "a"]);
        git(&here, &["push", "-q", "origin", "main"]);
        git(&here, &["checkout", "-q", "-b", "feat/a"]);
        git(&here, &["commit", "-q", "--allow-empty", "-m", "b"]);

        let folder = here.to_str().expect("path");
        let branch = |own: &str| GitBranchName::new(own).expect("branch");
        let (own, main) = (branch("feat/a"), branch("main"));
        assert_eq!(CliBranchGit.current_branch(folder).await.as_deref(), Some("feat/a"));
        let sub = here.join("sub");
        std::fs::create_dir(&sub).expect("folder");
        assert_eq!(CliBranchGit.current_branch(sub.to_str().expect("path")).await, None);
        let address = CliBranchGit.remote_address(folder, "origin").await.expect("remote");
        assert_eq!(address.as_deref(), server.to_str());
        assert_eq!(CliBranchGit.remote_address(folder, "other").await.expect("remote"), None);

        let outgoing = |own: GitBranchName| {
            let main = main.clone();
            async move { CliBranchGit.outgoing(folder, "origin", &own, &main).await.expect("compare") }
        };
        assert_eq!(outgoing(branch("nope")).await, None);
        let before = OutgoingBranch { commits: 1, to_send: 1 };
        assert_eq!(outgoing(own.clone()).await, Some(before));
        CliBranchGit.send(folder, "origin", &own).await.expect("send");
        assert_eq!(outgoing(own.clone()).await, Some(OutgoingBranch { commits: 1, to_send: 0 }));

        git(&here, &["commit", "-q", "--amend", "--allow-empty", "-m", "c"]);
        assert!(CliBranchGit.send(folder, "origin", &own).await.is_err());
    }
}
