//! [`GitRegistryCache`].

use std::path::{Path, PathBuf};

use application::registry::ports::RegistryCache;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{CacheUsage, CommitSha, IncomingCommit, Registry, RegistryLayer};

use super::git_command::git;

const MAX_CLONES: usize = 8;

/// Bounded clone cache under the configuration folder.
pub struct GitRegistryCache {
    root: PathBuf,
}

impl GitRegistryCache {
    /// Cache at `config_dir/registry-cache`.
    #[must_use]
    pub fn new(config_dir: &Path) -> Self {
        Self { root: config_dir.join("registry-cache") }
    }

    fn dir_of(&self, registry: &Registry) -> PathBuf {
        self.root.join(registry.id().as_str())
    }

    async fn bound(&self) -> Result<(), PortError> {
        tokio::fs::create_dir_all(&self.root)
            .await
            .map_err(|e| PortError::Io(format!("mkdir cache: {e}")))?;
        let mut entries = Vec::new();
        let mut dir = tokio::fs::read_dir(&self.root)
            .await
            .map_err(|e| PortError::Io(format!("read cache: {e}")))?;
        while let Some(entry) =
            dir.next_entry().await.map_err(|e| PortError::Io(format!("read cache: {e}")))?
        {
            let meta = entry.metadata().await.ok();
            let modified = meta.and_then(|m| m.modified().ok());
            entries.push((modified, entry.path()));
        }
        entries.sort_by_key(|(modified, _)| *modified);
        while entries.len() > MAX_CLONES {
            if let Some((_, path)) = entries.first().cloned() {
                let _ = tokio::fs::remove_dir_all(path).await;
                entries.remove(0);
            } else {
                break;
            }
        }
        Ok(())
    }
}

async fn dir_size(path: &Path) -> u64 {
    let mut total = 0_u64;
    let mut stack = vec![path.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(mut dir) = tokio::fs::read_dir(&current).await else {
            continue;
        };
        while let Ok(Some(entry)) = dir.next_entry().await {
            let Ok(meta) = entry.metadata().await else {
                continue;
            };
            if meta.is_dir() {
                stack.push(entry.path());
            } else {
                total = total.saturating_add(meta.len());
            }
        }
    }
    total
}

#[async_trait]
impl RegistryCache for GitRegistryCache {
    async fn fetch(&self, registry: &Registry) -> Result<CommitSha, PortError> {
        self.bound().await?;
        let dir = self.dir_of(registry);
        if !dir.join(".git").exists() && !dir.join("HEAD").exists() {
            if dir.exists() {
                tokio::fs::remove_dir_all(&dir)
                    .await
                    .map_err(|e| PortError::Io(format!("reset cache: {e}")))?;
            }
            tokio::fs::create_dir_all(&self.root)
                .await
                .map_err(|e| PortError::Io(format!("mkdir cache: {e}")))?;
            git(None, &["clone", "--", registry.url().as_str(), dir.to_str().unwrap_or("")])
                .await
                .map_err(|_| PortError::invalid("registry.sync_failed", registry.url().as_str()))?;
        } else {
            git(Some(&dir), &["fetch", "--force", "--tags", "origin"])
                .await
                .map_err(|_| PortError::invalid("registry.sync_failed", registry.url().as_str()))?;
        }
        let git_ref = registry.git_ref().as_str();
        let sha = match git(Some(&dir), &["rev-parse", &format!("refs/tags/{git_ref}^{{commit}}")])
            .await
        {
            Ok(sha) => sha,
            Err(_) => git(Some(&dir), &["rev-parse", &format!("origin/{git_ref}^{{commit}}")])
                .await
                .or(git(Some(&dir), &["rev-parse", &format!("{git_ref}^{{commit}}")]).await)
                .map_err(|_| PortError::invalid("registry.sync_failed", git_ref))?,
        };
        CommitSha::new(sha).map_err(PortError::rejected)
    }

    async fn checkout(&self, registry: &Registry, commit: &CommitSha) -> Result<(), PortError> {
        let dir = self.dir_of(registry);
        git(Some(&dir), &["checkout", "--detach", commit.as_str()]).await?;
        Ok(())
    }

    async fn clone_dir(&self, registry: &Registry) -> Result<String, PortError> {
        Ok(self.dir_of(registry).to_string_lossy().into_owned())
    }

    async fn incoming_commits(
        &self,
        registry: &Registry,
        from: Option<&CommitSha>,
        to: &CommitSha,
        layer: RegistryLayer,
    ) -> Result<Vec<IncomingCommit>, PortError> {
        let dir = self.dir_of(registry);
        let range = from.map_or_else(
            || to.as_str().to_owned(),
            |from| format!("{}..{}", from.as_str(), to.as_str()),
        );
        let log = git(Some(&dir), &["log", "--format=%H%x1f%s%x1f%an%x1f%ct", &range])
            .await
            .unwrap_or_default();
        let mut commits = Vec::new();
        for line in log.lines() {
            let mut parts = line.split('\u{1f}');
            let Some(sha) = parts.next() else {
                continue;
            };
            let summary = parts.next().unwrap_or("").to_owned();
            let author = parts.next().unwrap_or("").to_owned();
            let secs: u64 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            if let Ok(sha) = CommitSha::new(sha) {
                commits.push(IncomingCommit::new(sha, layer, summary, author, secs * 1000));
            }
        }
        Ok(commits)
    }

    async fn usage(&self) -> Result<CacheUsage, PortError> {
        self.bound().await?;
        let mut count = 0_u32;
        let mut bytes = 0_u64;
        if let Ok(mut dir) = tokio::fs::read_dir(&self.root).await {
            while let Ok(Some(entry)) = dir.next_entry().await {
                count = count.saturating_add(1);
                bytes = bytes.saturating_add(dir_size(&entry.path()).await);
            }
        }
        Ok(CacheUsage::new(count, bytes))
    }
}
