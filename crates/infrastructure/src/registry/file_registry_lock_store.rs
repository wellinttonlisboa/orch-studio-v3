//! [`FileRegistryLockStore`].

use std::sync::Arc;

use application::project::ports::ProjectRepository;
use application::registry::ports::RegistryLockStore;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{
    CommitSha, LockEntry, ProjectId, RegistryLayer, RegistryLock, RegistryRef, RegistryUrl,
};
use serde::{Deserialize, Serialize};

use crate::shared::safe_project_path::atomic_write;

/// Lockfile in `.code/registry.lock`.
pub struct FileRegistryLockStore {
    projects: Arc<dyn ProjectRepository>,
}

#[derive(Debug, Serialize, Deserialize)]
struct LockFile {
    #[serde(default)]
    registries: Vec<StoredLock>,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredLock {
    layer: String,
    url: String,
    #[serde(rename = "ref")]
    git_ref: String,
    commit: String,
}

impl FileRegistryLockStore {
    /// Store that finds the project folder through `projects`.
    #[must_use]
    pub const fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    async fn path_of(&self, project_id: &ProjectId) -> Result<std::path::PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", project_id.as_str()))?;
        Ok(std::path::Path::new(project.path().as_str()).join(".code").join("registry.lock"))
    }
}

fn render(lock: &RegistryLock) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    for entry in lock.entries() {
        out.push_str("[[registries]]\n");
        let _ = writeln!(out, "layer = \"{}\"", entry.layer().lock_id());
        let _ = writeln!(out, "url = \"{}\"", entry.url().as_str());
        let _ = writeln!(out, "ref = \"{}\"", entry.git_ref().as_str());
        let _ = writeln!(out, "commit = \"{}\"\n", entry.commit().as_str());
    }
    out
}

#[async_trait]
impl RegistryLockStore for FileRegistryLockStore {
    async fn load(&self, project_id: &ProjectId) -> Result<RegistryLock, PortError> {
        let path = self.path_of(project_id).await?;
        match tokio::fs::read_to_string(&path).await {
            Ok(text) => {
                let parsed: LockFile = toml::from_str(&text)
                    .map_err(|e| PortError::unreadable("registry.lock_unreadable", e))?;
                let mut entries = Vec::new();
                for row in parsed.registries {
                    entries.push(LockEntry::new(
                        RegistryLayer::parse(&row.layer).map_err(PortError::rejected)?,
                        RegistryUrl::new(row.url).map_err(PortError::rejected)?,
                        RegistryRef::new(row.git_ref).map_err(PortError::rejected)?,
                        CommitSha::new(row.commit).map_err(PortError::rejected)?,
                    ));
                }
                Ok(RegistryLock::new(entries))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(RegistryLock::empty()),
            Err(error) => Err(PortError::Io(format!("read lockfile: {error}"))),
        }
    }

    async fn save(&self, project_id: &ProjectId, lock: &RegistryLock) -> Result<(), PortError> {
        let path = self.path_of(project_id).await?;
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| PortError::Io(format!("mkdir .code: {e}")))?;
        }
        atomic_write(&path, render(lock).as_bytes()).await
    }

    async fn text(&self, project_id: &ProjectId) -> Result<String, PortError> {
        let path = self.path_of(project_id).await?;
        match tokio::fs::read_to_string(&path).await {
            Ok(text) => Ok(text),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
            Err(error) => Err(PortError::Io(format!("read lockfile: {error}"))),
        }
    }
}
