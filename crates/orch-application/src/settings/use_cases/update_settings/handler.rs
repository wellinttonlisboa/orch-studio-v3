//! [`UpdateSettingsHandler`].

use std::collections::BTreeMap;

use orch_domain::{
    AgentKindSlug, AppSettings, DefaultAgentConfig, DeveloperProfile, LanguagePreference,
    ThemePreference, WorkflowStage,
};

use super::output::UpdateSettingsOutput;
use super::query::UpdateSettingsQuery;
use crate::settings::ports::AppSettingsRepository;
use crate::shared::ports::PortError;

/// Persists machine-wide app settings.
pub struct UpdateSettingsHandler<'a> {
    repo: &'a dyn AppSettingsRepository,
}

impl<'a> UpdateSettingsHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn AppSettingsRepository) -> Self {
        Self { repo }
    }

    /// Validates, saves, and returns settings.
    pub async fn handle(
        &self,
        query: UpdateSettingsQuery,
    ) -> Result<UpdateSettingsOutput, PortError> {
        let theme = ThemePreference::from_str_token(&query.theme)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let language = LanguagePreference::from_str_token(&query.language)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let developer_profile = DeveloperProfile::new(
            query.developer_name,
            query.developer_email,
            query.developer_handle,
        )
        .map_err(|e| PortError::Validation(e.to_string()))?;
        let global = optional_kind_slug(query.global_agent_kind)?;
        let stage_overrides = parse_stage_map(query.stage_agent_kinds)?;
        let default_agent_config = DefaultAgentConfig::new(global, stage_overrides);
        let settings =
            AppSettings::restore(theme, language, developer_profile, default_agent_config);
        self.repo.save(&settings).await?;
        Ok(UpdateSettingsOutput { settings })
    }
}

fn optional_kind_slug(raw: Option<String>) -> Result<Option<AgentKindSlug>, PortError> {
    match raw {
        None => Ok(None),
        Some(value) if value.trim().is_empty() => Ok(None),
        Some(value) => {
            AgentKindSlug::new(value).map(Some).map_err(|e| PortError::Validation(e.to_string()))
        }
    }
}

fn parse_stage_map(
    raw: BTreeMap<String, String>,
) -> Result<BTreeMap<WorkflowStage, AgentKindSlug>, PortError> {
    let mut out = BTreeMap::new();
    for (stage_token, slug) in raw {
        let stage = WorkflowStage::from_str_token(&stage_token)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let kind = AgentKindSlug::new(slug).map_err(|e| PortError::Validation(e.to_string()))?;
        out.insert(stage, kind);
    }
    Ok(out)
}
