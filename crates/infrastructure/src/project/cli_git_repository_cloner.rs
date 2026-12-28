//! GitHub clone adapter via the `git` CLI.

use std::path::Path;
use std::process::Stdio;

use crate::shared::safe_project_path::path_is_symlink;
use application::project::ports::GitRepositoryCloner;
use application::shared::ports::PortError;
use domain::{GitHubRepoRef, WorkspacePath};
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
            return Err(PortError::invalid("project.folder_taken", ""));
        }
        if let Some(parent) = dest.parent() {
            if parent.exists() && path_is_symlink(parent) {
                return Err(PortError::invalid("file.unsafe_path", parent.display().to_string()));
            }
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", parent.display())))?;
        }

        let output = Command::new("git")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("LC_ALL", "C")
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
            if is_out_of_reach(&stderr) {
                let name = format!("{}/{}", repo.owner(), repo.repo());
                return Err(PortError::missing("project.repository_out_of_reach", name));
            }
            return Err(PortError::Git(stderr.trim().to_owned()));
        }
        Ok(())
    }
}

/// GitHub answers the same for a repository that does not exist and for one that is private. Then
/// git wants to ask for a login, and there is nobody to answer it here.
fn is_out_of_reach(told: &str) -> bool {
    ["Repository not found", "could not read Username", "Authentication failed"]
        .iter()
        .any(|own| told.contains(own))
}

#[cfg(test)]
mod tests {
    use super::is_out_of_reach;

    #[test]
    fn a_repository_that_cannot_be_reached_is_told_apart_from_other_failures() {
        assert!(is_out_of_reach("remote: Repository not found.\nfatal: repository 'x' not found"));
        assert!(is_out_of_reach("fatal: could not read Username for 'https://github.com': x"));
        assert!(!is_out_of_reach("fatal: unable to access: Could not resolve host: github.com"));
    }
}
