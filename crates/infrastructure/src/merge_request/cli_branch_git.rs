//! [`CliBranchGit`].

use std::path::Path;

use application::merge_request::ports::{BranchGit, OutgoingBranch};
use application::shared::ports::PortError;
use domain::GitBranchName;

use super::person_git::person_git;
use crate::worktree::{CliCardWorktreeGit, validate_remote_name};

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
        let twin = format!("refs/remotes/{remote}/{}", branch.as_str());
        let (to_send, to_bring) = if exists(folder, &twin).await {
            let to_send = count(folder, &[&own, "--not", &twin]).await?;
            (to_send, count(folder, &[&twin, "--not", &own]).await?)
        } else {
            let all = format!("--remotes={remote}");
            (count(folder, &[&own, "--not", &all]).await?, 0)
        };
        let there = format!("refs/remotes/{remote}/{}", target.as_str());
        let here = format!("refs/heads/{}", target.as_str());
        let commits = if exists(folder, &there).await {
            count(folder, &[&own, "--not", &there]).await?
        } else if exists(folder, &here).await {
            count(folder, &[&own, "--not", &here]).await?
        } else {
            to_send
        };
        Ok(Some(OutgoingBranch { commits, to_send, to_bring }))
    }

    async fn send(
        &self,
        folder: &str,
        remote: &str,
        branch: &GitBranchName,
    ) -> Result<(), PortError> {
        validate_remote_name(remote)?;
        let own = format!("refs/heads/{0}:refs/heads/{0}", branch.as_str());
        let args = ["push", "--set-upstream", remote, &own];
        let output = person_git(folder, &args, &[]).await?;
        if output.status.success() {
            return Ok(());
        }
        let said = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        if ["non-fast-forward", "fetch first"].iter().any(|own| said.contains(own)) {
            // Now it is known what the server has.
            let _ = person_git(folder, &["fetch", remote, branch.as_str()], &[]).await;
            return Err(changed_there(branch));
        }
        Err(PortError::Git(said))
    }

    async fn bring(
        &self,
        folder: &str,
        remote: &str,
        branch: &GitBranchName,
    ) -> Result<(), PortError> {
        validate_remote_name(remote)?;
        let fetched = person_git(folder, &["fetch", remote, branch.as_str()], &[]).await?;
        if !fetched.status.success() {
            return Err(PortError::Git(String::from_utf8_lossy(&fetched.stderr).trim().to_owned()));
        }
        let twin = format!("refs/remotes/{remote}/{}", branch.as_str());
        let merged = person_git(folder, &["merge", "--no-edit", &twin], &[]).await?;
        if merged.status.success() {
            return Ok(());
        }
        let subject = branch.as_str().to_owned();
        if exists(Path::new(folder), "MERGE_HEAD").await {
            run_git(Path::new(folder), &["merge", "--abort"]).await?;
            return Err(PortError::Refused { code: "merge_request.bring_conflict", subject });
        }
        // Git did not begin: it would write over something that is in no commit.
        Err(PortError::Refused { code: "merge_request.bring_needs_commit", subject })
    }
}

fn changed_there(branch: &GitBranchName) -> PortError {
    let subject = branch.as_str().to_owned();
    PortError::Refused { code: "merge_request.branch_changed", subject }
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
        let address = CliBranchGit.remote_address(folder, "origin").await.expect("remote");
        // The folder of macOS for temporary files is a link.
        let server_folder = std::fs::canonicalize(&server).expect("server");
        let told = std::fs::canonicalize(address.expect("address")).expect("told");
        assert_eq!(told, server_folder);
        assert_eq!(CliBranchGit.remote_address(folder, "other").await.expect("remote"), None);

        let outgoing = |own: GitBranchName| {
            let main = main.clone();
            async move { CliBranchGit.outgoing(folder, "origin", &own, &main).await.expect("compare") }
        };
        assert_eq!(outgoing(branch("nope")).await, None);
        let before = OutgoingBranch { commits: 1, to_send: 1, to_bring: 0 };
        assert_eq!(outgoing(own.clone()).await, Some(before));
        CliBranchGit.send(folder, "origin", &own).await.expect("send");
        assert_eq!(
            outgoing(own.clone()).await,
            Some(OutgoingBranch { commits: 1, to_send: 0, to_bring: 0 })
        );

        git(&here, &["commit", "-q", "--amend", "--allow-empty", "-m", "c"]);
        let error = CliBranchGit.send(folder, "origin", &own).await.expect_err("changed");
        assert_eq!(error.message(), ("merge_request.branch_changed", "feat/a"));
        assert_eq!(
            outgoing(own.clone()).await,
            Some(OutgoingBranch { commits: 1, to_send: 1, to_bring: 1 })
        );
    }

    #[tokio::test]
    async fn what_somebody_sent_is_joined_or_everything_stays_as_it_was() {
        let dir = tempfile::tempdir().expect("folder");
        git(dir.path(), &["init", "--bare", "-b", "main", "server.git"]);
        for own in ["here", "there"] {
            git(dir.path(), &["clone", "-q", "server.git", own]);
            let folder = dir.path().join(own);
            git(&folder, &["config", "user.name", "a"]);
            git(&folder, &["config", "user.email", "a@b"]);
        }
        let (here, there) = (dir.path().join("here"), dir.path().join("there"));
        let write = |folder: &Path, name: &str, text: &str| {
            std::fs::write(folder.join(name), text).expect("write");
            git(folder, &["add", "."]);
            git(folder, &["commit", "-q", "-m", text]);
        };
        git(&here, &["checkout", "-q", "-B", "feat/a"]);
        write(&here, "a.txt", "one");
        git(&here, &["push", "-q", "origin", "feat/a"]);
        git(&there, &["fetch", "-q"]);
        git(&there, &["checkout", "-q", "feat/a"]);
        write(&there, "b.txt", "two");
        git(&there, &["push", "-q", "origin", "feat/a"]);
        write(&here, "c.txt", "three");

        let folder = here.to_str().expect("path");
        let own = GitBranchName::new("feat/a").expect("branch");
        assert!(CliBranchGit.send(folder, "origin", &own).await.is_err());
        CliBranchGit.bring(folder, "origin", &own).await.expect("bring");
        assert!(here.join("b.txt").is_file());
        CliBranchGit.send(folder, "origin", &own).await.expect("send");

        git(&there, &["pull", "-q", "--ff-only"]);
        write(&there, "a.txt", "theirs");
        git(&there, &["push", "-q", "origin", "feat/a"]);
        std::fs::write(here.join("a.txt"), "loose").expect("write");
        let error = CliBranchGit.bring(folder, "origin", &own).await.expect_err("loose");
        assert_eq!(error.message().0, "merge_request.bring_needs_commit");
        write(&here, "a.txt", "mine");
        let error = CliBranchGit.bring(folder, "origin", &own).await.expect_err("conflict");
        assert_eq!(error.message().0, "merge_request.bring_conflict");
        assert_eq!(std::fs::read_to_string(here.join("a.txt")).expect("read"), "mine");
        assert!(!exists(&here, "MERGE_HEAD").await);
    }
}
