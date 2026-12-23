//! Project agent defaults transport contract.

use std::collections::BTreeMap;

use orch_domain::ProjectAgentDefaults;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Per-project agent defaults on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct ProjectAgentDefaultsDto {
    /// Optional project default agent slug.
    pub project_agent_kind: Option<String>,
    /// Stage override slugs.
    pub stage_agent_kinds: BTreeMap<String, String>,
}

impl From<ProjectAgentDefaults> for ProjectAgentDefaultsDto {
    fn from(value: ProjectAgentDefaults) -> Self {
        let mut stage_agent_kinds = BTreeMap::new();
        for (stage, slug) in value.stage_overrides() {
            stage_agent_kinds.insert(stage.as_str().to_owned(), slug.as_str().to_owned());
        }
        Self {
            project_agent_kind: value.project_default().map(|s| s.as_str().to_owned()),
            stage_agent_kinds,
        }
    }
}
