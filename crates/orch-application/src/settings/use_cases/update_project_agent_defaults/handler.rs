//! [`UpdateProjectAgentDefaultsHandler`].

use std::collections::BTreeMap;

use orch_domain::{AgentKindSlug, ProjectAgentDefaults, ProjectId, WorkflowStage};

use super::output::UpdateProjectAgentDefaultsOutput;
use super::query::UpdateProjectAgentDefaultsQuery;
use crate::project::ports::ProjectRepository;
use crate::settings::ports::ProjectAgentDefaultsRepository;
use crate::shared::ports::PortError;

/// Persists per-project agent CLI defaults.
pub struct UpdateProjectAgentDefaultsHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn ProjectAgentDefaultsRepository,
}

impl<'a> UpdateProjectAgentDefaultsHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn ProjectAgentDefaultsRepository,
    ) -> Self {
        Self { projects, repo }
    }

    /// Validates and saves project defaults.
    pub async fn handle(
        &self,
        query: UpdateProjectAgentDefaultsQuery,
    ) -> Result<UpdateProjectAgentDefaultsOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let project_default = optional_kind_slug(query.project_agent_kind)?;
        let stage_overrides = parse_stage_map(query.stage_agent_kinds)?;
        let defaults = ProjectAgentDefaults::restore(project_default, stage_overrides);
        self.repo.save(&project_id, &defaults).await?;
        Ok(UpdateProjectAgentDefaultsOutput { defaults })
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
