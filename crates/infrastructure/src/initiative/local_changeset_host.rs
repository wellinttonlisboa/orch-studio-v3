//! [`LocalChangesetHost`].

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use application::initiative::ports::ChangesetHost;
use application::shared::ports::PortError;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::shared::safe_project_path::atomic_write;

/// Draft PRs kept on this machine. Nothing merges by itself.
pub struct LocalChangesetHost {
    path: PathBuf,
    next: AtomicU64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredDraft {
    project_id: String,
    branch: String,
    title: String,
    label: String,
    open: bool,
}

impl LocalChangesetHost {
    /// Host at `config_dir/initiative-drafts.json`.
    #[must_use]
    pub fn new(config_dir: &Path) -> Self {
        Self { path: config_dir.join("initiative-drafts.json"), next: AtomicU64::new(1) }
    }

    async fn read(&self) -> Result<Vec<StoredDraft>, PortError> {
        match tokio::fs::read(&self.path).await {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| PortError::unreadable("initiative.unreadable", e)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(PortError::Io(format!("read drafts: {error}"))),
        }
    }

    async fn write(&self, rows: &[StoredDraft]) -> Result<(), PortError> {
        let bytes = serde_json::to_vec_pretty(rows)
            .map_err(|e| PortError::Repository(format!("encode drafts: {e}")))?;
        atomic_write(&self.path, &bytes).await
    }
}

#[async_trait]
impl ChangesetHost for LocalChangesetHost {
    async fn open_draft(
        &self,
        project_id: &str,
        branch: &str,
        title: &str,
    ) -> Result<String, PortError> {
        let mut rows = self.read().await?;
        if let Some(existing) =
            rows.iter().find(|own| own.project_id == project_id && own.branch == branch && own.open)
        {
            return Ok(existing.label.clone());
        }
        let number = rows.len() as u64 + self.next.fetch_add(1, Ordering::Relaxed);
        let label = format!("Draft PR #{number}");
        rows.push(StoredDraft {
            project_id: project_id.to_owned(),
            branch: branch.to_owned(),
            title: title.to_owned(),
            label: label.clone(),
            open: true,
        });
        self.write(&rows).await?;
        Ok(label)
    }

    async fn close_draft(&self, project_id: &str, pull_request: &str) -> Result<(), PortError> {
        let mut rows = self.read().await?;
        for row in &mut rows {
            if row.project_id == project_id && row.label == pull_request {
                row.open = false;
            }
        }
        self.write(&rows).await
    }
}
