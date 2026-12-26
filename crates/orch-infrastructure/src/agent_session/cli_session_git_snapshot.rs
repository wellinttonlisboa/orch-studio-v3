//! Git tree capture and restore for session rewind.

use std::path::PathBuf;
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
}

#[async_trait::async_trait]
impl SessionGitSnapshot for CliSessionGitSnapshot {
    async fn capture_tree(&self, project_id: &ProjectId) -> Result<Option<String>, PortError> {
        let root = self.repo_root(project_id).await?;
        if !Self::git_ok(&root).await {
            return Ok(None);
        }
        let out = Command::new("git")
            .args(["write-tree"])
            .current_dir(&root)
            .output()
            .await
            .map_err(|e| PortError::Io(format!("git write-tree: {e}")))?;
        if !out.status.success() {
            return Ok(None);
        }
        let sha = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        if sha.is_empty() { Ok(None) } else { Ok(Some(sha)) }
    }

    async fn preview_restore(
        &self,
        project_id: &ProjectId,
        tree_sha: &str,
    ) -> Result<Vec<RewindFileChange>, PortError> {
        let root = self.repo_root(project_id).await?;
        if !Self::git_ok(&root).await {
            return Ok(Vec::new());
        }
        let out = Command::new("git")
            .args(["diff", "--name-status", "HEAD", tree_sha])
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
