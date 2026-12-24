//! GitHub clone adapter via the `git` CLI.

use std::path::Path;
use std::process::Stdio;

use crate::shared::safe_project_path::path_is_symlink;
use orch_application::project::ports::GitRepositoryCloner;
use orch_application::shared::ports::PortError;
use orch_domain::{GitHubRepoRef, WorkspacePath};
use tokio::process::Command;

/// Clones repositories with `git clone -- <url> <path>`.
#[derive(Debug, Default, Clone, Copy)]
pub struct CliGitRepositoryCloner;

#[async_trait::async_trait]
impl GitRepositoryCloner for CliGitRepositoryCloner {
    async fn clone_repository(
        &self,
        repo: &GitHubRepoRef,
        destination: &WorkspacePath,
    ) -> Result<(), PortError> {
        let dest = Path::new(destination.as_str());
        if dest.exists() {
            return Err(PortError::Validation("destination already exists".to_owned()));
        }
        if let Some(parent) = dest.parent() {
            if parent.exists() && path_is_symlink(parent) {
                return Err(PortError::Validation(format!(
                    "refusing parent symlink: {}",
                    parent.display()
                )));
            }
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", parent.display())))?;
        }

        let output = Command::new("git")
            .env("GIT_TERMINAL_PROMPT", "0")
            .arg("clone")
            .arg("--")
            .arg(repo.clone_url())
            .arg(destination.as_str())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .map_err(|e| PortError::Git(format!("spawn git clone: {e}")))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(PortError::Git(stderr.trim().to_owned()));
        }
        Ok(())
    }
}
