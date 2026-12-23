//! [`ProjectAgentDefaults`] per-project agent CLI defaults.

use std::collections::BTreeMap;

use crate::agent::AgentKindSlug;

use super::default_agent_config::DefaultAgentConfig;
use super::workflow_stage::WorkflowStage;

/// Agent CLI defaults stored under a project `.orch-v3/settings.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectAgentDefaults {
    project_default: Option<AgentKindSlug>,
    stage_overrides: BTreeMap<WorkflowStage, AgentKindSlug>,
}

impl ProjectAgentDefaults {
    /// Empty defaults (inherit global settings in the UI).
    #[must_use]
    /// Returns `empty`.
    pub fn empty() -> Self {
        Self { project_default: None, stage_overrides: BTreeMap::new() }
    }

    /// Restores persisted defaults.
    pub fn restore(
        project_default: Option<AgentKindSlug>,
        stage_overrides: BTreeMap<WorkflowStage, AgentKindSlug>,
    ) -> Self {
        Self { project_default, stage_overrides }
    }

    /// Converts into a [`DefaultAgentConfig`] shape for shared DTO mapping.
    #[must_use]
    /// Returns `as_agent_config`.
    pub fn as_agent_config(&self) -> DefaultAgentConfig {
        DefaultAgentConfig::new(self.project_default.clone(), self.stage_overrides.clone())
    }

    /// Project-wide default agent kind.
    #[must_use]
    /// Returns `project_default`.
    pub fn project_default(&self) -> Option<&AgentKindSlug> {
        self.project_default.as_ref()
    }

    /// Per-stage overrides for this project.
    #[must_use]
    /// Returns `stage_overrides`.
    pub fn stage_overrides(&self) -> &BTreeMap<WorkflowStage, AgentKindSlug> {
        &self.stage_overrides
    }
}
