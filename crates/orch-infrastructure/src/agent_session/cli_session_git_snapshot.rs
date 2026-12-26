//! Git tree capture and restore for session rewind.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use orch_application::agent_session::ports::SessionGitSnapshot;
use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{ProjectId, RewindFileChange};
use tokio::process::Command;

/// CLI git adapter for checkpoint snapshots.
pub struct CliSessionGitSnapshot {
    projects: Arc<dyn ProjectRepository>,
}

impl CliSessionGitSnapshot {
    /// Constructs the adapter.
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    async fn repo_root(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        Ok(PathBuf::from(project.path().as_str()))
    }

    async fn git_ok(root: &PathBuf) -> bool {
        Command::new("git")
            .args(["rev-parse", "--is-inside-work-tree"])
            .current_dir(root)
            .output()
            .await
            .is_ok_and(|out| out.status.success())
    }

    fn validate_tree_sha(tree_sha: &str) -> Result<(), PortError> {
        let len = tree_sha.len();
        if len != 40 && len != 64 {
            return Err(PortError::Validation("invalid git tree sha length".into()));
        }
        if !tree_sha.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(PortError::Validation("invalid git tree sha".into()));
        }
        Ok(())
    }

    fn temp_index_path(root: &Path) -> PathBuf {
        root.join(".git").join(format!("orch-tmp-index-{}", std::process::id()))
    }

    async fn git_with_index(
        root: &Path,
        index_path: &Path,
        args: &[&str],
    ) -> Result<(), PortError> {
        let out = Command::new("git")
            .args(args)
            .env("GIT_INDEX_FILE", index_path)
            .current_dir(root)
            .output()
            .await
            .map_err(|e| PortError::Io(format!("git {}: {e}", args.join(" "))))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(PortError::Repository(format!("git {} failed: {stderr}", args.join(" "))));
        }
        Ok(())
    }

    async fn capture_working_tree_sha(root: &Path) -> Result<Option<String>, PortError> {
        let index_path = Self::temp_index_path(root);
        if index_path.exists() {
            let _ = tokio::fs::remove_file(&index_path).await;
        }
        let result = async {
            Self::git_with_index(root, &index_path, &["read-tree", "HEAD"]).await?;
            Self::git_with_index(root, &index_path, &["add", "-A"]).await?;
            let out = Command::new("git")
                .args(["write-tree"])
                .env("GIT_INDEX_FILE", &index_path)
                .current_dir(root)
                .output()
                .await
                .map_err(|e| PortError::Io(format!("git write-tree: {e}")))?;
            if !out.status.success() {
                return Ok(None);
            }
            let sha = String::from_utf8_lossy(&out.stdout).trim().to_owned();
            if sha.is_empty() { Ok(None) } else { Ok(Some(sha)) }
        }
        .await;
        let _ = tokio::fs::remove_file(&index_path).await;
        result
    }
}

#[async_trait::async_trait]
impl SessionGitSnapshot for CliSessionGitSnapshot {
    async fn capture_tree(&self, project_id: &ProjectId) -> Result<Option<String>, PortError> {
        let root = self.repo_root(project_id).await?;
        if !Self::git_ok(&root).await {
            return Ok(None);
        }
        Self::capture_working_tree_sha(&root).await
    }

    async fn preview_restore(
        &self,
        project_id: &ProjectId,
        tree_sha: &str,
    ) -> Result<Vec<RewindFileChange>, PortError> {
        Self::validate_tree_sha(tree_sha)?;
        let root = self.repo_root(project_id).await?;
        if !Self::git_ok(&root).await {
            return Ok(Vec::new());
        }
        let out = Command::new("git")
            .args(["diff", "--name-status", tree_sha])
            .current_dir(&root)
            .output()
            .await
            .map_err(|e| PortError::Io(format!("git diff: {e}")))?;
        if !out.status.success() {
            return Ok(Vec::new());
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let mut changes = Vec::new();
        for line in text.lines() {
            let mut parts = line.split_whitespace();
            let Some(status) = parts.next() else { continue };
            let Some(path) = parts.next() else { continue };
            let kind = match status {
                "M" => "modified",
                "A" => "added",
                "D" => "deleted",
                _ => "changed",
            };
            changes.push(RewindFileChange { path: path.to_owned(), change_kind: kind.into() });
        }
        Ok(changes)
    }

    async fn restore_tree(&self, project_id: &ProjectId, tree_sha: &str) -> Result<(), PortError> {
        Self::validate_tree_sha(tree_sha)?;
        let root = self.repo_root(project_id).await?;
        if !Self::git_ok(&root).await {
            return Err(PortError::Validation("git worktree not available".into()));
        }
        let out = Command::new("git")
            .args(["checkout", tree_sha, "--", "."])
            .current_dir(&root)
            .output()
            .await
            .map_err(|e| PortError::Io(format!("git checkout: {e}")))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(PortError::Repository(format!("git checkout failed: {stderr}")));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::CliSessionGitSnapshot;

    #[test]
    fn rejects_flag_like_tree_sha() {
        assert!(CliSessionGitSnapshot::validate_tree_sha("-bad").is_err());
    }

    #[test]
    fn accepts_40_char_hex_sha() {
        assert!(
            CliSessionGitSnapshot::validate_tree_sha("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
                .is_ok()
        );
    }
}
