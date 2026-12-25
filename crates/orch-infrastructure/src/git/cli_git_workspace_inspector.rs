//! Git CLI [`GitWorkspaceInspector`] adapter.

use std::path::Path;
use std::process::Stdio;

use orch_application::git::ports::GitWorkspaceInspector;
use orch_application::shared::ports::PortError;
use orch_domain::{
    GitWorkspaceInspection, GitWorkspaceInspectionParts, ProjectPath, suggest_default_base_branch,
};
use tokio::process::Command;

/// Invokes `git` to inspect workspace metadata.
#[derive(Debug, Default, Clone, Copy)]
pub struct CliGitWorkspaceInspector;

impl CliGitWorkspaceInspector {
    async fn run_git(root: &Path, args: &[&str]) -> Result<String, PortError> {
        let output = Command::new("git")
            .args(args)
            .current_dir(root)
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

    async fn has_git(root: &Path) -> bool {
        tokio::fs::metadata(root.join(".git")).await.is_ok()
    }

    async fn current_branch(root: &Path) -> Option<String> {
        Self::run_git(root, &["rev-parse", "--abbrev-ref", "HEAD"])
            .await
            .ok()
            .filter(|s| !s.is_empty() && s != "HEAD")
    }

    async fn dirty_count(root: &Path) -> u32 {
        let Ok(output) = Self::run_git(root, &["status", "--porcelain"]).await else {
            return 0;
        };
        u32::try_from(output.lines().filter(|line| !line.trim().is_empty()).count())
            .unwrap_or(u32::MAX)
    }

    async fn worktree_count(root: &Path) -> u32 {
        let Ok(output) = Self::run_git(root, &["worktree", "list", "--porcelain"]).await else {
            return u32::from(Self::has_git(root).await);
        };
        let count = output.lines().filter(|line| line.starts_with("worktree ")).count().max(1);
        u32::try_from(count).unwrap_or(1)
    }

    async fn default_remote(root: &Path) -> Option<String> {
        if Self::run_git(root, &["remote", "get-url", "origin"]).await.is_ok() {
            return Some("origin".to_owned());
        }
        let output = Self::run_git(root, &["remote"]).await.ok()?;
        let first = output.lines().next()?.trim();
        if first.is_empty() { None } else { Some(first.to_owned()) }
    }

    async fn local_branches(root: &Path) -> Vec<String> {
        let Ok(output) = Self::run_git(root, &["branch", "--format=%(refname:short)"]).await else {
            return Vec::new();
        };
        output.lines().map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect()
    }

    async fn remote_branches(root: &Path) -> Vec<String> {
        let Ok(output) = Self::run_git(root, &["branch", "-r", "--format=%(refname:short)"]).await
        else {
            return Vec::new();
        };
        output
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "HEAD")
            .filter_map(|name| {
                name.strip_prefix("origin/")
                    .map(str::to_owned)
                    .or_else(|| if name.contains('/') { None } else { Some(name.to_owned()) })
            })
            .collect()
    }

    async fn origin_head_branch(root: &Path) -> Option<String> {
        let symbolic =
            Self::run_git(root, &["symbolic-ref", "refs/remotes/origin/HEAD"]).await.ok()?;
        symbolic.strip_prefix("refs/remotes/origin/").map(str::to_owned).or_else(|| {
            symbolic.strip_prefix("refs/heads/").map(str::to_owned).or(if symbolic.is_empty() {
                None
            } else {
                Some(symbolic)
            })
        })
    }
}

#[async_trait::async_trait]
impl GitWorkspaceInspector for CliGitWorkspaceInspector {
    async fn inspect(&self, root: &ProjectPath) -> Result<GitWorkspaceInspection, PortError> {
        let path = Path::new(root.as_str());
        if !Self::has_git(path).await {
            return Ok(GitWorkspaceInspection::without_git());
        }

        let current_branch = Self::current_branch(path).await;
        let dirty_change_count = Self::dirty_count(path).await;
        let worktree_count = Self::worktree_count(path).await;
        let default_remote = Self::default_remote(path).await;
        let local_branches = Self::local_branches(path).await;
        let remote_branches = Self::remote_branches(path).await;
        let origin_head = Self::origin_head_branch(path).await;
        let suggested_default_base_branch =
            suggest_default_base_branch(origin_head.as_deref(), &remote_branches, &local_branches);

        Ok(GitWorkspaceInspection::assemble(GitWorkspaceInspectionParts {
            has_git: true,
            current_branch,
            dirty_change_count,
            worktree_count,
            default_remote,
            local_branches,
            remote_branches,
            suggested_default_base_branch,
        }))
    }
}
