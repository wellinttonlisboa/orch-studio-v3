//! File-backed [`AttentionShortcutSettingsRepository`].

use std::path::{Path, PathBuf};

use application::settings::attention_shortcut_settings::AttentionAndShortcutSettings;
use application::settings::ports::AttentionShortcutSettingsRepository;
use application::shared::ports::PortError;
use domain::{AttentionChoices, AttentionPreferences, ShortcutOverrides};

use super::attention_shortcut_settings_schema::{
    StoredAttentionChoices, StoredAttentionShortcutSettings,
};
use crate::project::persistence::ensure_config_dir;
use crate::shared::safe_project_path::atomic_write;

const FILE_NAME: &str = "attention_shortcuts.json";

pub struct FileAttentionShortcutSettingsRepository {
    config_dir: PathBuf,
}

impl FileAttentionShortcutSettingsRepository {
    #[must_use]
    pub fn new(config_dir: PathBuf) -> Self {
        Self { config_dir }
    }

    fn path(&self) -> PathBuf {
        self.config_dir.join(FILE_NAME)
    }

    fn from_stored(
        raw: StoredAttentionShortcutSettings,
    ) -> Result<AttentionAndShortcutSettings, PortError> {
        let attention = AttentionPreferences::restore(
            raw.notify_on_needs_you,
            raw.notify_on_gate_failure,
            raw.notify_on_automation_failure,
            raw.projects
                .into_iter()
                .map(|(id, own)| {
                    let own = AttentionChoices {
                        needs_you: own.needs_you,
                        gate_failure: own.gate_failure,
                        automation_failure: own.automation_failure,
                    };
                    (id, own)
                })
                .collect(),
        )
        .map_err(PortError::rejected)?;
        let shortcuts =
            ShortcutOverrides::restore(raw.shortcut_bindings).map_err(PortError::rejected)?;
        Ok(AttentionAndShortcutSettings::new(attention, shortcuts))
    }

    fn to_stored(settings: &AttentionAndShortcutSettings) -> StoredAttentionShortcutSettings {
        StoredAttentionShortcutSettings {
            notify_on_needs_you: settings.attention().notify_on_needs_you(),
            notify_on_gate_failure: settings.attention().notify_on_gate_failure(),
            notify_on_automation_failure: settings.attention().notify_on_automation_failure(),
            projects: settings
                .attention()
                .projects()
                .iter()
                .map(|(id, own)| {
                    let own = StoredAttentionChoices {
                        needs_you: own.needs_you,
                        gate_failure: own.gate_failure,
                        automation_failure: own.automation_failure,
                    };
                    (id.clone(), own)
                })
                .collect(),
            shortcut_bindings: settings.shortcuts().bindings().clone(),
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
impl AttentionShortcutSettingsRepository for FileAttentionShortcutSettingsRepository {
    async fn load(&self) -> Result<AttentionAndShortcutSettings, PortError> {
        let path = self.path();
        match tokio::fs::symlink_metadata(&path).await {
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return Ok(AttentionAndShortcutSettings::default_values());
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
        let raw: StoredAttentionShortcutSettings = serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("parse {}: {e}", path.display())))?;
        Self::from_stored(raw)
    }

    async fn save(&self, settings: &AttentionAndShortcutSettings) -> Result<(), PortError> {
        ensure_config_dir(&self.config_dir).await?;
        let path = self.path();
        refuse_if_symlink(&path).await?;
        let raw = Self::to_stored(settings);
        let bytes = serde_json::to_vec_pretty(&raw)
            .map_err(|e| PortError::Repository(format!("encode attention settings: {e}")))?;
        atomic_write(Path::new(&path), &bytes).await
    }
}
