//! Git CLI [`CardGitRepository`] adapter. Every command runs in the card worktree.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use application::card_git::ports::{CardGitRepository, CardGitWorktreeSnapshot};
use application::shared::ports::PortError;
use domain::{CardGitArea, CardGitCommit, CardGitDiff, CardGitFile, CommitMessage};
use tokio::process::Command;

/// Invokes `git` inside a card worktree.
#[derive(Debug, Default, Clone, Copy)]
pub struct CliCardGitRepository;

impl CliCardGitRepository {
    async fn run_git(cwd: &Path, args: &[&str]) -> Result<String, PortError> {
        Self::run_git_allow(cwd, args, false).await
    }

    async fn run_git_allow(
        cwd: &Path,
        args: &[&str],
        allow_diff: bool,
    ) -> Result<String, PortError> {
        let output = Command::new("git")
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(cwd)
            .env("GIT_TERMINAL_PROMPT", "0")
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .map_err(|e| PortError::Git(format!("spawn git: {e}")))?;
        let ok = output.status.success() || (allow_diff && output.status.code() == Some(1));
        if !ok {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(PortError::Git(stderr.trim().to_owned()));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    async fn numstat(cwd: &Path, cached: bool) -> Result<HashMap<String, (u32, u32)>, PortError> {
        let mut args = vec!["diff", "--numstat"];
        if cached {
            args.push("--cached");
        }
        let text = Self::run_git(cwd, &args).await?;
        Ok(parse_numstat(&text))
    }

    async fn read_file(path: &Path) -> String {
        tokio::fs::read_to_string(path).await.unwrap_or_default()
    }

    async fn show_blob(cwd: &Path, spec: &str) -> String {
        Self::run_git(cwd, &["show", spec]).await.unwrap_or_default()
    }
}

fn parse_numstat(text: &str) -> HashMap<String, (u32, u32)> {
    let mut map = HashMap::new();
    for line in text.lines() {
        let mut parts = line.split('\t');
        let add = parts.next().unwrap_or("0");
        let del = parts.next().unwrap_or("0");
        let path = parts.next().unwrap_or("").to_owned();
        if path.is_empty() {
            continue;
        }
        let additions = add.parse().unwrap_or(0);
        let deletions = del.parse().unwrap_or(0);
        map.insert(path, (additions, deletions));
    }
    map
}

fn parse_ahead_behind(text: &str) -> (u32, u32) {
    let mut parts = text.split_whitespace();
    let behind = parts.next().and_then(|own| own.parse().ok()).unwrap_or(0);
    let ahead = parts.next().and_then(|own| own.parse().ok()).unwrap_or(0);
    (ahead, behind)
}

#[async_trait::async_trait]
impl CardGitRepository for CliCardGitRepository {
    async fn snapshot(
        &self,
        worktree: &str,
        base: &str,
    ) -> Result<CardGitWorktreeSnapshot, PortError> {
        let cwd = Path::new(worktree);
        let porcelain = Self::run_git(cwd, &["status", "--porcelain=v1", "-uall"]).await?;
        let staged_counts = Self::numstat(cwd, true).await.unwrap_or_default();
        let unstaged_counts = Self::numstat(cwd, false).await.unwrap_or_default();
        let mut files = Vec::new();
        for line in porcelain.lines() {
            if line.len() < 3 {
                continue;
            }
            let xy = &line[0..2];
            let path = line[3..].trim().to_owned();
            if path.is_empty() {
                continue;
            }
            if xy == "??" {
                let additions = count_lines(&cwd.join(&path)).await;
                files.push(CardGitFile::new(path, CardGitArea::Untracked, additions, 0));
                continue;
            }
            let index = xy.chars().next().unwrap_or(' ');
            let tree = xy.chars().nth(1).unwrap_or(' ');
            if index != ' ' && index != '?' {
                let (add, del) = staged_counts.get(&path).copied().unwrap_or((0, 0));
                files.push(CardGitFile::new(path.clone(), CardGitArea::Staged, add, del));
            }
            if tree != ' ' && tree != '?' {
                let (add, del) = unstaged_counts.get(&path).copied().unwrap_or((0, 0));
                files.push(CardGitFile::new(path, CardGitArea::Unstaged, add, del));
            }
        }

        let range = format!("{base}...HEAD");
        let counts = Self::run_git(cwd, &["rev-list", "--left-right", "--count", &range])
            .await
            .unwrap_or_else(|_| "0\t0".to_owned());
        let (ahead, behind) = parse_ahead_behind(&counts);
        let base_stat = Self::run_git(cwd, &["diff", "--numstat", base]).await.unwrap_or_default();
        let base_counts = parse_numstat(&base_stat);
        let additions = base_counts.values().map(|own| own.0).sum();
        let deletions = base_counts.values().map(|own| own.1).sum();

        let log =
            Self::run_git(cwd, &["log", "--format=%H%x09%s%x09%an", &format!("{base}..HEAD")])
                .await
                .unwrap_or_default();
        let commits = log
            .lines()
            .filter_map(|line| {
                let mut parts = line.splitn(3, '\t');
                Some(CardGitCommit::new(parts.next()?, parts.next()?, parts.next().unwrap_or("")))
            })
            .collect();

        Ok(CardGitWorktreeSnapshot { files, commits, ahead, behind, additions, deletions })
    }

    async fn stage(&self, worktree: &str, paths: &[String]) -> Result<(), PortError> {
        let cwd = Path::new(worktree);
        if paths.is_empty() {
            Self::run_git(cwd, &["add", "-A"]).await?;
        } else {
            let mut args = vec!["add", "--"];
            for path in paths {
                args.push(path);
            }
            Self::run_git(cwd, &args).await?;
        }
        Ok(())
    }

    async fn unstage(&self, worktree: &str, paths: &[String]) -> Result<(), PortError> {
        let cwd = Path::new(worktree);
        if paths.is_empty() {
            Self::run_git(cwd, &["restore", "--staged", "."]).await?;
        } else {
            let mut args = vec!["restore", "--staged", "--"];
            for path in paths {
                args.push(path);
            }
            Self::run_git(cwd, &args).await?;
        }
        Ok(())
    }

    async fn discard(&self, worktree: &str, paths: &[String]) -> Result<(), PortError> {
        let cwd = Path::new(worktree);
        let snapshot = self.snapshot(worktree, "HEAD").await?;
        let targets: Vec<String> = if paths.is_empty() {
            snapshot
                .files
                .iter()
                .filter(|file| file.area() != CardGitArea::Staged)
                .map(|file| file.path().to_owned())
                .collect()
        } else {
            paths.to_vec()
        };
        for path in targets {
            let file = snapshot.files.iter().find(|own| own.path() == path);
            match file.map(domain::CardGitFile::area) {
                Some(CardGitArea::Untracked) => {
                    let full = cwd.join(&path);
                    if full.is_file() {
                        tokio::fs::remove_file(&full)
                            .await
                            .map_err(|e| PortError::Io(e.to_string()))?;
                    }
                }
                _ => {
                    Self::run_git(cwd, &["restore", "--worktree", "--", &path]).await?;
                }
            }
        }
        Ok(())
    }

    async fn commit(&self, worktree: &str, message: &CommitMessage) -> Result<String, PortError> {
        let cwd = Path::new(worktree);
        Self::run_git(cwd, &["commit", "-m", message.as_str()]).await?;
        Self::run_git(cwd, &["rev-parse", "HEAD"]).await
    }

    async fn amend(&self, worktree: &str, message: &CommitMessage) -> Result<String, PortError> {
        let cwd = Path::new(worktree);
        Self::run_git(cwd, &["commit", "--amend", "-m", message.as_str()]).await?;
        Self::run_git(cwd, &["rev-parse", "HEAD"]).await
    }

    async fn push(&self, worktree: &str, remote: &str, force: bool) -> Result<(), PortError> {
        let cwd = Path::new(worktree);
        if force {
            Self::run_git(cwd, &["push", "--force-with-lease", "-u", remote, "HEAD"]).await?;
        } else {
            Self::run_git(cwd, &["push", "-u", remote, "HEAD"]).await?;
        }
        Ok(())
    }

    async fn pull_rebase(&self, worktree: &str, remote: &str, base: &str) -> Result<(), PortError> {
        let cwd = Path::new(worktree);
        Self::run_git(cwd, &["pull", "--rebase", remote, base]).await?;
        Ok(())
    }

    async fn fetch(&self, worktree: &str, remote: &str) -> Result<(), PortError> {
        let cwd = Path::new(worktree);
        Self::run_git(cwd, &["fetch", remote]).await?;
        Ok(())
    }

    async fn sync(&self, worktree: &str, remote: &str, base: &str) -> Result<(), PortError> {
        self.fetch(worktree, remote).await?;
        let cwd = Path::new(worktree);
        let onto = format!("{remote}/{base}");
        Self::run_git(cwd, &["rebase", &onto]).await?;
        Ok(())
    }

    async fn diff(&self, worktree: &str, path: &str) -> Result<CardGitDiff, PortError> {
        let cwd = Path::new(worktree);
        let full = cwd.join(path);
        let tracked = Self::run_git(cwd, &["ls-files", "--", path]).await.unwrap_or_default();
        if tracked.trim().is_empty() {
            let new_contents = Self::read_file(&full).await;
            let patch =
                Self::run_git_allow(cwd, &["diff", "--no-index", "--", "/dev/null", path], true)
                    .await
                    .unwrap_or_default();
            return Ok(CardGitDiff::new(path, patch, "", new_contents));
        }
        let patch = Self::run_git(cwd, &["diff", "HEAD", "--", path]).await.unwrap_or_default();
        let old_contents = Self::show_blob(cwd, &format!("HEAD:{path}")).await;
        let new_contents = Self::read_file(&full).await;
        Ok(CardGitDiff::new(path, patch, old_contents, new_contents))
    }

    async fn diffs(&self, worktree: &str) -> Result<Vec<CardGitDiff>, PortError> {
        let snapshot = self.snapshot(worktree, "HEAD").await?;
        let mut seen = Vec::new();
        let mut diffs = Vec::new();
        for file in snapshot.files {
            if seen.iter().any(|path| path == file.path()) {
                continue;
            }
            seen.push(file.path().to_owned());
            diffs.push(self.diff(worktree, file.path()).await?);
        }
        Ok(diffs)
    }

    async fn current_branch(&self, worktree: &str) -> Result<Option<String>, PortError> {
        let cwd = Path::new(worktree);
        let branch = Self::run_git(cwd, &["rev-parse", "--abbrev-ref", "HEAD"]).await?;
        if branch.is_empty() || branch == "HEAD" { Ok(None) } else { Ok(Some(branch)) }
    }
}

async fn count_lines(path: &PathBuf) -> u32 {
    let text = tokio::fs::read_to_string(path).await.unwrap_or_default();
    u32::try_from(text.lines().count()).unwrap_or(u32::MAX)
}

#[cfg(test)]
#[path = "cli_card_git_repository_test.rs"]
mod tests;
