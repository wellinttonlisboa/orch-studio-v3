//! File-backed [`AppSettingsRepository`].

use std::path::{Path, PathBuf};

use orch_application::settings::ports::AppSettingsRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{
    AgentKindSlug, AppSettings, DefaultAgentConfig, DeveloperProfile, LanguagePreference,
    ThemePreference, WorkflowStage,
};

use super::settings_file_schema::StoredAppSettings;
use crate::project::persistence::ensure_config_dir;
use crate::shared::safe_project_path::atomic_write;

const SETTINGS_FILE: &str = "settings.json";

/// Persists app settings in the user config directory.
pub struct FileAppSettingsRepository {
    config_dir: PathBuf,
}

impl FileAppSettingsRepository {
    /// Uses the same config directory as registered projects.
    #[must_use]
    pub fn new(config_dir: PathBuf) -> Self {
        Self { config_dir }
    }

    fn settings_path(&self) -> PathBuf {
        self.config_dir.join(SETTINGS_FILE)
    }

    fn from_stored(raw: StoredAppSettings) -> Result<AppSettings, PortError> {
        let theme = ThemePreference::from_str_token(&raw.theme)
            .map_err(|e| PortError::Repository(e.to_string()))?;
        let language = LanguagePreference::from_str_token(&raw.language)
            .map_err(|e| PortError::Repository(e.to_string()))?;
        let developer_profile =
            DeveloperProfile::new(raw.developer_name, raw.developer_email, raw.developer_handle)
                .map_err(|e| PortError::Repository(e.to_string()))?;
        let global = optional_slug(raw.global_agent_kind)?;
        let mut stage_overrides = std::collections::BTreeMap::new();
        for (stage_token, slug) in raw.stage_agent_kinds {
            let stage = WorkflowStage::from_str_token(&stage_token)
                .map_err(|e| PortError::Repository(e.to_string()))?;
            let kind =
                AgentKindSlug::new(slug).map_err(|e| PortError::Repository(e.to_string()))?;
            stage_overrides.insert(stage, kind);
        }
        Ok(AppSettings::restore(
            theme,
            language,
            developer_profile,
            DefaultAgentConfig::new(global, stage_overrides),
        ))
    }

    fn to_stored(settings: &AppSettings) -> StoredAppSettings {
        let mut stage_agent_kinds = std::collections::BTreeMap::new();
        for (stage, slug) in settings.default_agent_config().stage_overrides() {
            stage_agent_kinds.insert(stage.as_str().to_owned(), slug.as_str().to_owned());
        }
        StoredAppSettings {
            theme: settings.theme().as_str().to_owned(),
            language: settings.language().as_str().to_owned(),
            developer_name: settings.developer_profile().name().map(str::to_owned),
            developer_email: settings.developer_profile().email().map(str::to_owned),
            developer_handle: settings.developer_profile().handle().map(str::to_owned),
            global_agent_kind: settings
                .default_agent_config()
                .global()
                .map(|s| s.as_str().to_owned()),
            stage_agent_kinds,
        }
    }
}

fn optional_slug(raw: Option<String>) -> Result<Option<AgentKindSlug>, PortError> {
    match raw {
        None => Ok(None),
        Some(value) if value.trim().is_empty() => Ok(None),
        Some(value) => {
            AgentKindSlug::new(value).map(Some).map_err(|e| PortError::Repository(e.to_string()))
        }
    }
}

#[async_trait::async_trait]
impl AppSettingsRepository for FileAppSettingsRepository {
    async fn load(&self) -> Result<AppSettings, PortError> {
        let path = self.settings_path();
        if !path.exists() {
            return Ok(AppSettings::default_values());
        }
        let bytes = tokio::fs::read(&path)
            .await
            .map_err(|e| PortError::Repository(format!("read {}: {e}", path.display())))?;
        let raw: StoredAppSettings = serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("parse {}: {e}", path.display())))?;
        Self::from_stored(raw)
    }

    async fn save(&self, settings: &AppSettings) -> Result<(), PortError> {
        ensure_config_dir(&self.config_dir).await?;
        let path = self.settings_path();
        let raw = Self::to_stored(settings);
        let bytes = serde_json::to_vec_pretty(&raw)
            .map_err(|e| PortError::Repository(format!("encode settings: {e}")))?;
        atomic_write(Path::new(&path), &bytes).await
    }
}
