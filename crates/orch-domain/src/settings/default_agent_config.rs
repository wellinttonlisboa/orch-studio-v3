//! [`DefaultAgentConfig`] global and staged agent CLI defaults.

use std::collections::BTreeMap;

use crate::agent::AgentKindSlug;

use super::error::SettingsError;
use super::workflow_stage::WorkflowStage;

/// Default agent CLI selection at global and workflow-stage scope.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DefaultAgentConfig {
    global: Option<AgentKindSlug>,
    stage_overrides: BTreeMap<WorkflowStage, AgentKindSlug>,
}

impl DefaultAgentConfig {
    /// Empty configuration.
    #[must_use]
    /// Returns `empty`.
    pub fn empty() -> Self {
        Self::default()
    }

    /// Builds from optional global default and stage overrides.
    pub fn new(
        global: Option<AgentKindSlug>,
        stage_overrides: BTreeMap<WorkflowStage, AgentKindSlug>,
    ) -> Self {
        Self { global, stage_overrides }
    }

    /// Global default agent kind slug when set.
    #[must_use]
    /// Returns `global`.
    pub fn global(&self) -> Option<&AgentKindSlug> {
        self.global.as_ref()
    }

    /// Per-stage overrides.
    #[must_use]
    /// Returns `stage_overrides`.
    pub fn stage_overrides(&self) -> &BTreeMap<WorkflowStage, AgentKindSlug> {
        &self.stage_overrides
    }

    /// Replaces the global default.
    #[must_use]
    pub fn with_global(mut self, global: Option<AgentKindSlug>) -> Self {
        self.global = global;
        self
    }

    /// Parses an agent kind slug for API input.
    pub fn parse_kind_slug(raw: &str) -> Result<AgentKindSlug, SettingsError> {
        AgentKindSlug::new(raw).map_err(|e| SettingsError::InvalidAgentKindSlug(e.to_string()))
    }
}
