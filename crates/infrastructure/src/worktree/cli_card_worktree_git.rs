//! Git CLI [`CardWorktreeGit`] adapter.

use std::path::Path;
use std::process::Stdio;

use application::shared::ports::PortError;
use application::worktree::ports::CardWorktreeGit;
use domain::ProjectPath;
use tokio::process::Command;

use crate::shared::safe_project_path::resolve_safe_relative_path;

#[derive(Debug, Default, Clone, Copy)]
pub struct CliCardWorktreeGit;

impl CliCardWorktreeGit {
    pub(crate) async fn run_git_public(cwd: &Path, args: &[&str]) -> Result<String, PortError> {
        Self::run_git(cwd, args).await
    }

    async fn run_git(cwd: &Path, args: &[&str]) -> Result<String, PortError> {
        let output = Command::new("git")
            .args(args)
            .current_dir(cwd)
            // Nobody is there to answer.
            .env("GIT_TERMINAL_PROMPT", "0")
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .map_err(|e| PortError::Git(format!("spawn git: {e}")))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(PortError::Git(stderr.trim().to_owned()));
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    }

    fn resolve_worktree(
        repo_root: &Path,
        worktree_rel: &str,
    ) -> Result<std::path::PathBuf, PortError> {
        resolve_safe_relative_path(repo_root, worktree_rel)
    }
}

#[async_trait::async_trait]
impl CardWorktreeGit for CliCardWorktreeGit {
    async fn add_worktree(
        &self,
        repo_root: &ProjectPath,
        worktree_path: &str,
        branch: &str,
    ) -> Result<String, PortError> {
        let root = Path::new(repo_root.as_str());
        let target = Self::resolve_worktree(root, worktree_path)?;
        if target.exists() {
            return Err(PortError::invalid("worktree.already_exists", ""));
        }
        if let Some(parent) = target.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| PortError::Io(format!("mkdir {}: {e}", parent.display())))?;
        }
        Self::run_git(root, &["worktree", "add", "-B", branch, target.to_string_lossy().as_ref()])
            .await?;
        Self::run_git(&target, &["rev-parse", "HEAD"]).await
    }

    async fn remove_worktree(
        &self,
        repo_root: &ProjectPath,
        worktree_path: &str,
        force: bool,
    ) -> Result<(), PortError> {
        let root = Path::new(repo_root.as_str());
        let target = Self::resolve_worktree(root, worktree_path)?;
        let mut args = vec!["worktree", "remove"];
        if force {
            args.push("--force");
        }
        let target_str = target.to_string_lossy().into_owned();
        args.push(target_str.as_str());
        Self::run_git(root, &args).await?;
        Self::run_git(root, &["worktree", "prune"]).await?;
        Ok(())
    }

    async fn head_commit(&self, worktree_path: &str) -> Result<String, PortError> {
        let path = Path::new(worktree_path);
        Self::run_git(path, &["rev-parse", "HEAD"]).await
    }

    async fn is_worktree(&self, worktree_path: &str) -> bool {
        // Git would look at the folders above for one that has none of its own.
        Path::new(worktree_path).join(".git").exists()
    }

    async fn current_branch(&self, worktree_path: &str) -> Option<String> {
        if !self.is_worktree(worktree_path).await {
            return None;
        }
        let args = ["symbolic-ref", "--short", "--quiet", "HEAD"];
        Self::run_git(Path::new(worktree_path), &args).await.ok()
    }

    async fn place_in_repository(&self, folder: &str) -> Result<String, PortError> {
        Self::run_git(Path::new(folder), &["rev-parse", "--show-prefix"]).await
    }

    async fn line_counts(&self, worktree_path: &str, base: &str) -> Result<(u32, u32), PortError> {
        let path = Path::new(worktree_path);
        // Compare with the merge-base so commits that landed only on the base stay out of the count.
        let merge_base = Self::run_git(path, &["merge-base", "HEAD", base]).await?;
        let output = Self::run_git(path, &["diff", "--numstat", &merge_base]).await?;
        let mut additions = 0_u32;
        let mut deletions = 0_u32;
        for line in output.lines() {
            let mut parts = line.split('\t');
            let added = parts.next().unwrap_or("0");
            let removed = parts.next().unwrap_or("0");
            if let Ok(value) = added.parse::<u32>() {
                additions = additions.saturating_add(value);
            }
            if let Ok(value) = removed.parse::<u32>() {
                deletions = deletions.saturating_add(value);
            }
        }
        Ok((additions, deletions))
    }

    async fn branch_merged_into(
        &self,
        repo_root: &domain::ProjectPath,
        branch: &str,
        base: &str,
    ) -> Result<bool, PortError> {
        let root = Path::new(repo_root.as_str());
        let known = format!("refs/heads/{branch}");
        if Self::run_git(root, &["rev-parse", "--verify", "--quiet", &known]).await.is_err() {
            return Ok(false);
        }
        let ancestor = Self::run_git(root, &["merge-base", "--is-ancestor", branch, base]).await;
        if ancestor.is_err() {
            return Ok(false);
        }
        let branch_sha = Self::run_git(root, &["rev-parse", branch]).await?;
        let base_sha = Self::run_git(root, &["rev-parse", base]).await?;
        if branch_sha.is_empty() || branch_sha == base_sha {
            return Ok(false);
        }
        // A branch that never left the base is still an ancestor after the base moves.
        let first_parent = Self::run_git(root, &["rev-list", "--first-parent", base]).await?;
        Ok(!first_parent.lines().any(|sha| sha == branch_sha))
    }

    async fn is_dirty(&self, worktree_path: &str) -> Result<bool, PortError> {
        let path = Path::new(worktree_path);
        if !path.join(".git").exists() && !path.join(".git").is_file() {
            let git_file = path.join(".git");
            if !git_file.exists() {
                return Ok(false);
            }
        }
        let out = Self::run_git(path, &["status", "--porcelain"]).await?;
        Ok(!out.trim().is_empty())
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command as StdCommand;

    use application::worktree::ports::CardWorktreeGit;
    use domain::ProjectPath;
    use tempfile::TempDir;

    use super::CliCardWorktreeGit;

    fn init_repo(dir: &std::path::Path) {
        StdCommand::new("git")
            .args(["init", "-b", "main"])
            .current_dir(dir)
            .output()
            .expect("git init");
        StdCommand::new("git")
            .args(["config", "user.email", "cs@test"])
            .current_dir(dir)
            .output()
            .expect("email");
        StdCommand::new("git")
            .args(["config", "user.name", "Code Studio"])
            .current_dir(dir)
            .output()
            .expect("name");
        std::fs::write(dir.join("README.md"), "cs").expect("readme");
        StdCommand::new("git").args(["add", "README.md"]).current_dir(dir).output().expect("add");
        StdCommand::new("git")
            .args(["commit", "-m", "init"])
            .current_dir(dir)
            .output()
            .expect("commit");
    }

    #[tokio::test]
    async fn add_list_remove_worktree_round_trip() {
        let repo = TempDir::new().expect("repo");
        init_repo(repo.path());
        let git = CliCardWorktreeGit;
        let root = ProjectPath::new(repo.path().to_string_lossy().into_owned()).expect("path");
        let rel = ".code/worktrees/card-a";
        let branch = "code/card-a";
        let head = git.add_worktree(&root, rel, branch).await.expect("add");
        assert_ne!(head, "");
        let wt = repo.path().join(rel);
        assert!(wt.join("README.md").is_file());
        let dirty = git.is_dirty(wt.to_string_lossy().as_ref()).await.expect("dirty");
        assert!(!dirty);
        git.remove_worktree(&root, rel, false).await.expect("remove");
        assert!(!wt.exists());
    }

    #[tokio::test]
    async fn line_counts_and_merge_follow_the_branch() {
        let repo = TempDir::new().expect("repo");
        init_repo(repo.path());
        let git = CliCardWorktreeGit;
        let root = ProjectPath::new(repo.path().to_string_lossy().into_owned()).expect("path");
        let rel = ".code/worktrees/card-sp-1";
        git.add_worktree(&root, rel, "card/sp-1-filter").await.expect("add");
        assert!(!git.branch_merged_into(&root, "card/sp-1-filter", "main").await.expect("fresh"));
        let wt = repo.path().join(rel);
        let other = ".code/worktrees/card-sp-2";
        git.add_worktree(&root, other, "card/sp-2-other").await.expect("other");
        std::fs::write(wt.join("README.md"), "changed\nmore\n").expect("write");
        StdCommand::new("git").args(["add", "README.md"]).current_dir(&wt).output().expect("add");
        StdCommand::new("git")
            .args([
                "-c",
                "user.email=cs@test",
                "-c",
                "user.name=Code Studio",
                "commit",
                "-m",
                "work",
            ])
            .current_dir(&wt)
            .output()
            .expect("commit");
        let (additions, deletions) =
            git.line_counts(wt.to_string_lossy().as_ref(), "main").await.expect("counts");
        assert!(additions > 0, "{additions} {deletions}");
        assert!(!git.branch_merged_into(&root, "card/sp-1-filter", "main").await.expect("before"));
        StdCommand::new("git")
            .args(["merge", "--no-ff", "-m", "merge", "card/sp-1-filter"])
            .current_dir(repo.path())
            .output()
            .expect("merge");
        assert!(git.branch_merged_into(&root, "card/sp-1-filter", "main").await.expect("after"));
        let other_wt = repo.path().join(other);
        let (other_add, other_del) = git
            .line_counts(other_wt.to_string_lossy().as_ref(), "main")
            .await
            .expect("other counts");
        assert_eq!((other_add, other_del), (0, 0));
        assert!(!git.branch_merged_into(&root, "card/sp-2-other", "main").await.expect("other"));
    }
}
