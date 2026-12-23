//! File-backed [`AttentionAcknowledgementRepository`].

use std::path::{Path, PathBuf};

use orch_application::notifications::ports::AttentionAcknowledgementRepository;
use orch_application::shared::ports::PortError;
use orch_domain::AttentionItemId;

use crate::shared::safe_project_path::{atomic_write, path_is_symlink};

use super::attention_ack_file_schema::AttentionAckFile;
use super::notification_paths::attention_acks_path;

pub struct FileAttentionAcknowledgementRepository {
    path: PathBuf,
}

impl FileAttentionAcknowledgementRepository {
    #[must_use]
    pub fn new() -> Self {
        Self { path: attention_acks_path() }
    }

    fn guard(path: &Path) -> Result<(), PortError> {
        if path.exists() && path_is_symlink(path) {
            return Err(PortError::Repository(format!(
                "refusing symlink attention ack file: {}",
                path.display()
            )));
        }
        Ok(())
    }

    async fn load(&self) -> Result<AttentionAckFile, PortError> {
        Self::guard(&self.path)?;
        if !self.path.exists() {
            return Ok(AttentionAckFile::default());
        }
        let bytes = tokio::fs::read(&self.path)
            .await
            .map_err(|e| PortError::Repository(format!("read {}: {e}", self.path.display())))?;
        serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("parse attention acks: {e}")))
    }

    async fn persist(&self, file: &AttentionAckFile) -> Result<(), PortError> {
        Self::guard(&self.path)?;
        let bytes = serde_json::to_vec_pretty(file)
            .map_err(|e| PortError::Repository(format!("encode attention acks: {e}")))?;
        atomic_write(&self.path, &bytes).await
    }
}

impl Default for FileAttentionAcknowledgementRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl AttentionAcknowledgementRepository for FileAttentionAcknowledgementRepository {
    async fn acknowledged_at(&self, item_id: &AttentionItemId) -> Result<Option<i64>, PortError> {
        let file = self.load().await?;
        Ok(file.acknowledged_at_unix_ms.get(item_id.as_str()).copied())
    }

    async fn acknowledge(
        &self,
        item_id: &AttentionItemId,
        acknowledged_at_unix_ms: i64,
    ) -> Result<(), PortError> {
        let mut file = self.load().await?;
        file.acknowledged_at_unix_ms.insert(item_id.as_str().to_owned(), acknowledged_at_unix_ms);
        self.persist(&file).await
    }
}
