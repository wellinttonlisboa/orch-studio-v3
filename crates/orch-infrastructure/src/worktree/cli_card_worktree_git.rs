//! Git CLI [`CardWorktreeGit`] adapter.

use std::path::Path;
use std::process::Stdio;

use orch_application::shared::ports::PortError;
use orch_application::worktree::ports::CardWorktreeGit;
use orch_domain::ProjectPath;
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
            return Err(PortError::Validation("worktree path already exists".into()));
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

    use orch_application::worktree::ports::CardWorktreeGit;
    use orch_domain::ProjectPath;
    use tempfile::TempDir;

    use super::CliCardWorktreeGit;

    fn init_repo(dir: &std::path::Path) {
        StdCommand::new("git")
            .args(["init", "-b", "main"])
            .current_dir(dir)
            .output()
            .expect("git init");
        StdCommand::new("git")
            .args(["config", "user.email", "orch@test"])
            .current_dir(dir)
            .output()
            .expect("email");
        StdCommand::new("git")
            .args(["config", "user.name", "Orch"])
            .current_dir(dir)
            .output()
            .expect("name");
        std::fs::write(dir.join("README.md"), "orch").expect("readme");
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
        let rel = ".orch-v3/worktrees/card-a";
        let branch = "orch/card-a";
        let head = git.add_worktree(&root, rel, branch).await.expect("add");
        assert_ne!(head, "");
        let wt = repo.path().join(rel);
        assert!(wt.join("README.md").is_file());
        let dirty = git.is_dirty(wt.to_string_lossy().as_ref()).await.expect("dirty");
        assert!(!dirty);
        git.remove_worktree(&root, rel, false).await.expect("remove");
        assert!(!wt.exists());
    }
}
