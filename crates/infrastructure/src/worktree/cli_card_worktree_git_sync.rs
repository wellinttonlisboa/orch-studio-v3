//! Git CLI [`CardWorktreeGitSync`] adapter.

use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use application::shared::ports::PortError;
use application::worktree::ports::CardWorktreeGitSync;
use domain::ProjectPath;
use tokio::process::Command;
use tokio::time::timeout;

use super::git_ref_validation::{validate_branch, validate_remote_name, validate_start_point};
use crate::shared::safe_project_path::resolve_safe_relative_path;
use crate::worktree::cli_card_worktree_git::CliCardWorktreeGit;
use crate::worktree::git_new_copies::mark_new_copy;
use crate::worktree::hide_worktrees::hide_worktrees;

/// Without the network, what is already here is enough.
const FETCH_LIMIT: Duration = Duration::from_secs(30);

#[derive(Debug, Default, Clone, Copy)]
pub struct CliCardWorktreeGitSync;

impl CliCardWorktreeGitSync {
    async fn run_git(cwd: &Path, args: &[&str]) -> Result<String, PortError> {
        CliCardWorktreeGit::run_git_public(cwd, args).await
    }

    fn worktree_abs(repo_root: &Path, rel: &str) -> Result<std::path::PathBuf, PortError> {
        resolve_safe_relative_path(repo_root, rel)
    }
}

#[async_trait::async_trait]
impl CardWorktreeGitSync for CliCardWorktreeGitSync {
    async fn try_fetch_remote_branch(
        &self,
        repo_root: &ProjectPath,
        remote: &str,
        branch: &str,
    ) -> Result<bool, PortError> {
        validate_remote_name(remote)?;
        validate_branch(branch)?;
        let root = Path::new(repo_root.as_str());
        let fetch = ["fetch", remote, branch];
        let result = timeout(FETCH_LIMIT, Self::run_git(root, &fetch)).await;
        Ok(matches!(result, Ok(Ok(_))))
    }

    async fn resolve_ref_sha(
        &self,
        repo_root: &ProjectPath,
        remote: &str,
        branch: &str,
        offline_fallback: bool,
    ) -> Result<String, PortError> {
        validate_remote_name(remote)?;
        validate_branch(branch)?;
        let root = Path::new(repo_root.as_str());
        let remote_ref = format!("{remote}/{branch}");
        if let Ok(sha) = Self::run_git(root, &["rev-parse", &remote_ref]).await {
            return Ok(sha);
        }
        if offline_fallback {
            return Self::run_git(root, &["rev-parse", branch]).await;
        }
        Err(PortError::Git(format!("cannot resolve ref {remote_ref}")))
    }

    async fn add_worktree_from_ref(
        &self,
        repo_root: &ProjectPath,
        worktree_path: &str,
        branch: &str,
        start_point: &str,
    ) -> Result<String, PortError> {
        validate_branch(branch)?;
        validate_start_point(start_point)?;
        let root = Path::new(repo_root.as_str());
        let target = Self::worktree_abs(root, worktree_path)?;
        if target.exists() {
            return Err(PortError::invalid("worktree.already_exists", ""));
        }
        if let Some(parent) = target.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| PortError::Io(format!("mkdir {}: {e}", parent.display())))?;
        }
        let target_str = target.to_string_lossy().into_owned();
        hide_worktrees(root).await?;
        // Forgets the folders that somebody deleted, or their branches would seem to be in use.
        Self::run_git(root, &["worktree", "prune"]).await?;
        let known = format!("refs/heads/{branch}");
        let exists =
            Self::run_git(root, &["rev-parse", "--verify", "--quiet", &known]).await.is_ok();
        // What is already in the branch stays there.
        let args = if exists {
            vec!["worktree", "add", &target_str, branch]
        } else {
            vec!["worktree", "add", "--no-track", "-b", branch, &target_str, start_point]
        };
        Self::run_git(root, &args).await?;
        mark_new_copy(&target).await?;
        Self::run_git(&target, &["rev-parse", "HEAD"]).await
    }

    async fn rev_list_ahead_behind(
        &self,
        repo_root: &ProjectPath,
        head: &str,
        base: &str,
    ) -> Result<(u32, u32), PortError> {
        validate_start_point(head)?;
        validate_start_point(base)?;
        let root = Path::new(repo_root.as_str());
        let behind_str =
            Self::run_git(root, &["rev-list", "--count", &format!("{head}..{base}")]).await?;
        let ahead_str =
            Self::run_git(root, &["rev-list", "--count", &format!("{base}..{head}")]).await?;
        let behind = behind_str.parse::<u32>().map_err(|e| PortError::Git(e.to_string()))?;
        let ahead = ahead_str.parse::<u32>().map_err(|e| PortError::Git(e.to_string()))?;
        Ok((ahead, behind))
    }

    async fn rebase_onto(
        &self,
        worktree_path: &str,
        new_base: &str,
        old_base: &str,
        branch: &str,
    ) -> Result<(), PortError> {
        validate_start_point(new_base)?;
        validate_start_point(old_base)?;
        validate_branch(branch)?;
        let path = Path::new(worktree_path);
        Self::run_git(path, &["rebase", "--onto", new_base, old_base, branch]).await?;
        Ok(())
    }

    async fn merge_base_into_head(&self, worktree_path: &str, base: &str) -> Result<(), PortError> {
        validate_start_point(base)?;
        let path = Path::new(worktree_path);
        Self::run_git(path, &["merge", base]).await?;
        Ok(())
    }

    async fn list_dirty_files(&self, worktree_path: &str) -> Result<Vec<String>, PortError> {
        let path = Path::new(worktree_path);
        let out = Self::run_git(path, &["status", "--porcelain"]).await?;
        Ok(out
            .lines()
            .filter_map(|line| {
                let trimmed = line.trim();
                if trimmed.len() < 4 {
                    return None;
                }
                let file = trimmed[3..].trim();
                if file.is_empty() { None } else { Some(file.to_owned()) }
            })
            .collect())
    }

    async fn is_branch_pushed(
        &self,
        repo_root: &ProjectPath,
        remote: &str,
        branch: &str,
    ) -> Result<bool, PortError> {
        validate_remote_name(remote)?;
        validate_branch(branch)?;
        let root = Path::new(repo_root.as_str());
        let remote_ref = format!("refs/remotes/{remote}/{branch}");
        let ahead =
            Self::run_git(root, &["rev-list", "--count", &format!("{remote_ref}..{branch}")])
                .await?;
        let count = ahead.parse::<u32>().map_err(|e| PortError::Git(e.to_string()))?;
        Ok(count == 0)
    }

    async fn try_create_pull_request(
        &self,
        repo_root: &ProjectPath,
        title: &str,
        head_branch: &str,
        base_branch: &str,
    ) -> Result<(Option<String>, Option<String>), PortError> {
        validate_branch(head_branch)?;
        validate_branch(base_branch)?;
        let root = Path::new(repo_root.as_str());
        let output = Command::new("gh")
            .args([
                "pr",
                "create",
                "--base",
                base_branch,
                "--head",
                head_branch,
                "--title",
                title,
                "--body",
                "",
            ])
            .current_dir(root)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .map_err(|e| PortError::Git(format!("spawn gh: {e}")))?;
        if output.status.success() {
            let url = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            return Ok((Some(url), None));
        }
        let preview =
            format!("gh pr create --base {base_branch} --head {head_branch} --title {title:?}");
        Ok((None, Some(preview)))
    }

    async fn list_commits_between(
        &self,
        repo_root: &ProjectPath,
        old_base: &str,
        branch: &str,
    ) -> Result<Vec<String>, PortError> {
        validate_start_point(old_base)?;
        validate_branch(branch)?;
        let root = Path::new(repo_root.as_str());
        let range = format!("{old_base}..{branch}");
        let out = Self::run_git(root, &["log", "--pretty=format:%s", &range]).await?;
        Ok(out.lines().map(str::to_owned).collect())
    }

    async fn abort_rebase_if_needed(&self, worktree_path: &str) -> Result<(), PortError> {
        let path = Path::new(worktree_path);
        let _ = Self::run_git(path, &["rebase", "--abort"]).await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command as StdCommand;

    fn run_git_sync(cwd: &Path, args: &[&str]) {
        let status = StdCommand::new("git").args(args).current_dir(cwd).status().expect("git");
        assert!(status.success(), "git {:?} failed in {}", args, cwd.display());
    }

    #[test]
    fn abort_rebase_cleans_up_conflict_in_linked_worktree() {
        let base = tempfile::tempdir().expect("tempdir");
        let main_repo = base.path().join("main");
        std::fs::create_dir(&main_repo).expect("mkdir");
        run_git_sync(&main_repo, &["init", "-b", "main"]);
        run_git_sync(
            &main_repo,
            &[
                "-c",
                "user.email=e2e@test",
                "-c",
                "user.name=E2E",
                "commit",
                "--allow-empty",
                "-m",
                "init",
            ],
        );
        std::fs::write(main_repo.join("conflict.txt"), "base\n").expect("write");
        run_git_sync(&main_repo, &["add", "conflict.txt"]);
        run_git_sync(
            &main_repo,
            &["-c", "user.email=e2e@test", "-c", "user.name=E2E", "commit", "-m", "base file"],
        );

        let worktree_path = base.path().join("wt");
        run_git_sync(
            &main_repo,
            &["worktree", "add", "-b", "feature/wt", worktree_path.to_str().expect("path"), "HEAD"],
        );
        std::fs::write(worktree_path.join("conflict.txt"), "feature\n").expect("write");
        run_git_sync(&worktree_path, &["add", "conflict.txt"]);
        run_git_sync(
            &worktree_path,
            &["-c", "user.email=e2e@test", "-c", "user.name=E2E", "commit", "-m", "feature change"],
        );

        std::fs::write(main_repo.join("conflict.txt"), "main\n").expect("write main");
        run_git_sync(&main_repo, &["add", "conflict.txt"]);
        run_git_sync(
            &main_repo,
            &["-c", "user.email=e2e@test", "-c", "user.name=E2E", "commit", "-m", "main change"],
        );

        let rebase = StdCommand::new("git")
            .args(["rebase", "main"])
            .current_dir(&worktree_path)
            .status()
            .expect("rebase");
        assert!(!rebase.success(), "expected rebase to conflict");

        let rt = tokio::runtime::Runtime::new().expect("runtime");
        rt.block_on(async {
            CliCardWorktreeGitSync
                .abort_rebase_if_needed(worktree_path.to_str().expect("wt path"))
                .await
                .expect("abort");
        });

        let status_out = StdCommand::new("git")
            .args(["status", "--porcelain"])
            .current_dir(&worktree_path)
            .output()
            .expect("status");
        assert!(status_out.status.success());
        let porcelain = String::from_utf8_lossy(&status_out.stdout);
        assert!(!porcelain.contains("rebase"), "worktree should not remain in rebase");
    }
}
