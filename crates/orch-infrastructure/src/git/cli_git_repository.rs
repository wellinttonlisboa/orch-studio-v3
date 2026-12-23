//! Git CLI [`GitRepository`] adapter.

use std::path::Path;
use std::process::Stdio;

use orch_application::git::ports::GitRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{CommitMessage, GitChangedFile, GitFileChangeKind, GitStatus, ProjectPath};
use tokio::process::Command;

/// Invokes the `git` binary for repository operations.
#[derive(Debug, Default, Clone, Copy)]
pub struct CliGitRepository;

impl CliGitRepository {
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
}

#[async_trait::async_trait]
impl GitRepository for CliGitRepository {
    async fn status(&self, root: &ProjectPath) -> Result<GitStatus, PortError> {
        let path = Path::new(root.as_str());
        if !path.join(".git").exists() {
            return Ok(GitStatus::new(None, true, 0, 0, vec![]));
        }

        let porcelain = Self::run_git(path, &["status", "--porcelain=v1", "-b"]).await?;
        let mut branch: Option<String> = None;
        let mut ahead = 0_u32;
        let mut behind = 0_u32;
        let mut files = Vec::new();

        for line in porcelain.lines() {
            if let Some(rest) = line.strip_prefix("## ") {
                branch = rest.split("...").next().map(str::trim).map(str::to_owned);
                if let Some(bracket) = rest.find('[') {
                    let inside = &rest[bracket + 1..rest.len().saturating_sub(1)];
                    for part in inside.split(',') {
                        let trimmed = part.trim();
                        if let Some(n) = trimmed.strip_prefix("ahead ") {
                            ahead = n.trim().parse().unwrap_or(0);
                        } else if let Some(n) = trimmed.strip_prefix("behind ") {
                            behind = n.trim().parse().unwrap_or(0);
                        }
                    }
                }
                continue;
            }
            if line.len() < 3 {
                continue;
            }
            let xy = &line[0..2];
            let file_path = line[3..].trim().to_owned();
            let kind = match xy {
                "??" => GitFileChangeKind::Untracked,
                "M " | "A " => GitFileChangeKind::Staged,
                "MM" | "AM" => GitFileChangeKind::StagedModified,
                "MD" | "AD" => GitFileChangeKind::Deleted,
                _ => GitFileChangeKind::Modified,
            };
            files.push(GitChangedFile::new(file_path, kind));
        }

        let is_clean = files.is_empty();
        Ok(GitStatus::new(branch, is_clean, ahead, behind, files))
    }

    async fn stage(&self, root: &ProjectPath, paths: &[String]) -> Result<(), PortError> {
        let path = Path::new(root.as_str());
        let mut args = vec!["add"];
        if paths.is_empty() {
            args.push("-A");
        } else {
            for p in paths {
                args.push(p.as_str());
            }
        }
        Self::run_git(path, &args).await?;
        Ok(())
    }

    async fn unstage(&self, root: &ProjectPath, paths: &[String]) -> Result<(), PortError> {
        let path = Path::new(root.as_str());
        let mut args = vec!["restore", "--staged"];
        if paths.is_empty() {
            args.push(".");
        } else {
            for p in paths {
                args.push(p.as_str());
            }
        }
        Self::run_git(path, &args).await?;
        Ok(())
    }

    async fn commit(&self, root: &ProjectPath, message: &CommitMessage) -> Result<(), PortError> {
        let path = Path::new(root.as_str());
        Self::run_git(path, &["commit", "-m", message.as_str()]).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process::Command as StdCommand;

    use super::*;

    fn run(cmd: &mut StdCommand) {
        let out = cmd.output().expect("run");
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }

    #[tokio::test]
    async fn status_tracks_modified_file() {
        let dir = tempfile::tempdir().expect("temp");
        run(StdCommand::new("git").args(["init"]).current_dir(dir.path()));
        run(StdCommand::new("git")
            .args(["config", "user.email", "test@example.com"])
            .current_dir(dir.path()));
        run(StdCommand::new("git").args(["config", "user.name", "Test"]).current_dir(dir.path()));
        fs::write(dir.path().join("readme.md"), "hello").expect("write");
        run(StdCommand::new("git").args(["add", "readme.md"]).current_dir(dir.path()));
        run(StdCommand::new("git").args(["commit", "-m", "init"]).current_dir(dir.path()));
        fs::write(dir.path().join("readme.md"), "change").expect("write");

        let repo = CliGitRepository;
        let status = repo
            .status(&ProjectPath::new(dir.path().to_string_lossy()).expect("path"))
            .await
            .expect("status");
        assert!(!status.is_clean());
        assert!(status.files().iter().any(|f| f.path() == "readme.md"));
    }
}
