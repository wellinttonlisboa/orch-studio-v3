//! File-backed [`PushSubscriptionRepository`].

use std::path::{Path, PathBuf};

use orch_application::notifications::ports::PushSubscriptionRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{DeviceId, PushSubscription, SubscriptionId};

use crate::shared::safe_project_path::{atomic_write, path_is_symlink};

use super::notification_paths::push_subscriptions_path;
use super::push_subscription_file_schema::{PushSubscriptionsFile, StoredPushSubscription};

pub struct FilePushSubscriptionRepository {
    path: PathBuf,
}

impl FilePushSubscriptionRepository {
    #[must_use]
    pub fn new() -> Self {
        Self { path: push_subscriptions_path() }
    }

    fn guard(path: &Path) -> Result<(), PortError> {
        if path.exists() && path_is_symlink(path) {
            return Err(PortError::Repository(format!(
                "refusing symlink push subscriptions file: {}",
                path.display()
            )));
        }
        Ok(())
    }

    async fn load(&self) -> Result<PushSubscriptionsFile, PortError> {
        Self::guard(&self.path)?;
        if !self.path.exists() {
            return Ok(PushSubscriptionsFile::default());
        }
        let bytes = tokio::fs::read(&self.path)
            .await
            .map_err(|e| PortError::Repository(format!("read {}: {e}", self.path.display())))?;
        serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("parse push subscriptions: {e}")))
    }

    async fn persist(&self, file: &PushSubscriptionsFile) -> Result<(), PortError> {
        Self::guard(&self.path)?;
        let bytes = serde_json::to_vec_pretty(file)
            .map_err(|e| PortError::Repository(format!("encode push subscriptions: {e}")))?;
        atomic_write(&self.path, &bytes).await
    }
}

impl Default for FilePushSubscriptionRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl PushSubscriptionRepository for FilePushSubscriptionRepository {
    async fn list(&self) -> Result<Vec<PushSubscription>, PortError> {
        let file = self.load().await?;
        file.subscriptions
            .into_iter()
            .map(|row| {
                let id = SubscriptionId::new(row.id)
                    .map_err(|e| PortError::Repository(e.to_string()))?;
                let device_id = match row.device_id {
                    None => None,
                    Some(raw) => {
                        Some(DeviceId::new(raw).map_err(|e| PortError::Repository(e.to_string()))?)
                    }
                };
                PushSubscription::restore(
                    id,
                    device_id,
                    row.endpoint,
                    row.p256dh,
                    row.auth_secret,
                    row.created_at_unix_ms,
                )
                .map_err(|e| PortError::Repository(e.to_string()))
            })
            .collect()
    }

    async fn find_by_id(&self, id: &SubscriptionId) -> Result<Option<PushSubscription>, PortError> {
        let items = self.list().await?;
        Ok(items.into_iter().find(|item| item.id() == id))
    }

    async fn save(&self, subscription: &PushSubscription) -> Result<(), PortError> {
        let mut file = self.load().await?;
        let stored = StoredPushSubscription {
            id: subscription.id().as_str().to_owned(),
            device_id: subscription.device_id().map(|id| id.as_str().to_owned()),
            endpoint: subscription.endpoint().to_owned(),
            p256dh: subscription.p256dh().to_owned(),
            auth_secret: subscription.auth_secret().to_owned(),
            created_at_unix_ms: subscription.created_at_unix_ms(),
        };
        if let Some(row) = file.subscriptions.iter_mut().find(|row| row.id == stored.id) {
            *row = stored;
        } else {
            file.subscriptions.push(stored);
        }
        self.persist(&file).await
    }

    async fn remove(&self, id: &SubscriptionId) -> Result<(), PortError> {
        let mut file = self.load().await?;
        file.subscriptions.retain(|row| row.id != id.as_str());
        self.persist(&file).await
    }
}
