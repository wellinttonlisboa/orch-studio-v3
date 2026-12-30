//! [`FileRegistryCatalog`].

use std::path::{Path, PathBuf};

use application::registry::ports::RegistryCatalog;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{
    CommitSha, Registry, RegistryId, RegistryLayer, RegistryRef, RegistryRestore, RegistryStatus,
    RegistryUrl,
};
use serde::{Deserialize, Serialize};

use crate::shared::safe_project_path::atomic_write;

/// JSON catalog in the configuration folder.
pub struct FileRegistryCatalog {
    path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredRegistry {
    id: String,
    name: String,
    url: String,
    git_ref: String,
    layer: String,
    commit: Option<String>,
    last_sync_unix_ms: Option<u64>,
    status: String,
    error_code: Option<String>,
}

impl FileRegistryCatalog {
    /// Catalog at `config_dir/registries.json`.
    #[must_use]
    pub fn new(config_dir: &Path) -> Self {
        Self { path: config_dir.join("registries.json") }
    }

    async fn read(&self) -> Result<Vec<StoredRegistry>, PortError> {
        match tokio::fs::read(&self.path).await {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| PortError::unreadable("registry.unreadable", e)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(PortError::Io(format!("read registries: {error}"))),
        }
    }

    async fn write(&self, rows: &[StoredRegistry]) -> Result<(), PortError> {
        let bytes = serde_json::to_vec_pretty(rows)
            .map_err(|e| PortError::Repository(format!("encode registries: {e}")))?;
        atomic_write(&self.path, &bytes).await
    }
}

fn to_domain(row: StoredRegistry) -> Result<Registry, PortError> {
    let status = match row.status.as_str() {
        "up_to_date" => RegistryStatus::UpToDate,
        "error" => RegistryStatus::Error,
        _ => RegistryStatus::UpdatesAvailable,
    };
    Ok(Registry::restore(RegistryRestore {
        id: RegistryId::new(row.id).map_err(PortError::rejected)?,
        name: row.name,
        url: RegistryUrl::new(row.url).map_err(PortError::rejected)?,
        git_ref: RegistryRef::new(row.git_ref).map_err(PortError::rejected)?,
        layer: RegistryLayer::parse(&row.layer).map_err(PortError::rejected)?,
        commit: row.commit.map(CommitSha::new).transpose().map_err(PortError::rejected)?,
        last_sync_unix_ms: row.last_sync_unix_ms,
        status,
        error_code: row.error_code,
    }))
}

fn from_domain(registry: &Registry) -> StoredRegistry {
    StoredRegistry {
        id: registry.id().as_str().to_owned(),
        name: registry.name().to_owned(),
        url: registry.url().as_str().to_owned(),
        git_ref: registry.git_ref().as_str().to_owned(),
        layer: registry.layer().lock_id().to_owned(),
        commit: registry.commit().map(|sha| sha.as_str().to_owned()),
        last_sync_unix_ms: registry.last_sync_unix_ms(),
        status: registry.status().as_str().to_owned(),
        error_code: registry.error_code().map(str::to_owned),
    }
}

#[async_trait]
impl RegistryCatalog for FileRegistryCatalog {
    async fn list(&self) -> Result<Vec<Registry>, PortError> {
        let rows = self.read().await?;
        rows.into_iter().map(to_domain).collect()
    }

    async fn find(&self, id: &RegistryId) -> Result<Option<Registry>, PortError> {
        Ok(self.list().await?.into_iter().find(|registry| registry.id() == id))
    }

    async fn save(&self, registry: &Registry) -> Result<(), PortError> {
        let mut rows = self.read().await?;
        let stored = from_domain(registry);
        if let Some(existing) = rows.iter_mut().find(|row| row.id == stored.id) {
            *existing = stored;
        } else {
            rows.push(stored);
        }
        self.write(&rows).await
    }

    async fn remove(&self, id: &RegistryId) -> Result<(), PortError> {
        let mut rows = self.read().await?;
        rows.retain(|row| row.id != id.as_str());
        self.write(&rows).await
    }
}
