//! File-backed [`UsagePrivacySettingsRepository`].

use std::path::{Path, PathBuf};

use application::settings::ports::UsagePrivacySettingsRepository;
use application::shared::ports::PortError;
use domain::{CliHistoryPermission, UsagePrivacySettings};

use super::usage_privacy_settings_schema::StoredUsagePrivacySettings;
use crate::project::persistence::ensure_config_dir;
use crate::shared::safe_project_path::atomic_write;

const FILE_NAME: &str = "usage_privacy.json";

/// Persists usage & privacy toggles under the config directory.
pub struct FileUsagePrivacySettingsRepository {
    config_dir: PathBuf,
}

impl FileUsagePrivacySettingsRepository {
    /// Uses the Code Studio config root.
    #[must_use]
    pub fn new(config_dir: PathBuf) -> Self {
        Self { config_dir }
    }

    fn path(&self) -> PathBuf {
        self.config_dir.join(FILE_NAME)
    }

    fn from_stored(raw: StoredUsagePrivacySettings) -> UsagePrivacySettings {
        UsagePrivacySettings::restore(
            raw.redact_vault_secrets,
            raw.quota_polling_enabled,
            raw.quota_polling_interval_secs,
        )
        .with_cli_history(match raw.cli_history_allowed {
            None => CliHistoryPermission::NotAsked,
            Some(true) => CliHistoryPermission::Allowed,
            Some(false) => CliHistoryPermission::Refused,
        })
    }

    fn to_stored(settings: &UsagePrivacySettings) -> StoredUsagePrivacySettings {
        StoredUsagePrivacySettings {
            redact_vault_secrets: settings.redact_vault_secrets(),
            quota_polling_enabled: settings.quota_polling_enabled(),
            quota_polling_interval_secs: settings.quota_polling_interval_secs(),
            cli_history_allowed: match settings.cli_history() {
                CliHistoryPermission::NotAsked => None,
                CliHistoryPermission::Allowed => Some(true),
                CliHistoryPermission::Refused => Some(false),
            },
        }
    }
}

async fn refuse_if_symlink(path: &Path) -> Result<(), PortError> {
    match tokio::fs::symlink_metadata(path).await {
        Ok(meta) if meta.file_type().is_symlink() => {
            Err(PortError::invalid("file.unsafe_path", path.display().to_string()))
        }
        Ok(_) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(PortError::Repository(format!("metadata {}: {err}", path.display()))),
    }
}

#[async_trait::async_trait]
impl UsagePrivacySettingsRepository for FileUsagePrivacySettingsRepository {
    async fn load(&self) -> Result<UsagePrivacySettings, PortError> {
        let path = self.path();
        match tokio::fs::symlink_metadata(&path).await {
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return Ok(UsagePrivacySettings::default_values());
            }
            Err(err) => {
                return Err(PortError::Repository(format!("metadata {}: {err}", path.display())));
            }
            Ok(meta) => {
                if meta.file_type().is_symlink() {
                    return Err(PortError::invalid("file.unsafe_path", path.display().to_string()));
                }
            }
        }
        let bytes = tokio::fs::read(&path)
            .await
            .map_err(|e| PortError::Repository(format!("read {}: {e}", path.display())))?;
        let raw: StoredUsagePrivacySettings = serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("parse {}: {e}", path.display())))?;
        Ok(Self::from_stored(raw))
    }

    async fn save(&self, settings: &UsagePrivacySettings) -> Result<(), PortError> {
        ensure_config_dir(&self.config_dir).await?;
        let path = self.path();
        refuse_if_symlink(&path).await?;
        let raw = Self::to_stored(settings);
        let bytes = serde_json::to_vec_pretty(&raw)
            .map_err(|e| PortError::Repository(format!("encode usage privacy: {e}")))?;
        atomic_write(Path::new(&path), &bytes).await
    }
}
