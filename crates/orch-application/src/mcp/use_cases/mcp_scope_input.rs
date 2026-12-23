//! Shared scope resolution for MCP commands.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::{McpServerScope, ProjectId};

/// Scope selector from API/CLI strings.
pub struct McpScopeInput {
    /// When set, scope is project; otherwise global.
    pub project_id: Option<String>,
}

impl McpScopeInput {
    /// Resolves to a domain scope.
    pub fn resolve(&self) -> Result<McpServerScope, PortError> {
        match &self.project_id {
            None => Ok(McpServerScope::Global),
            Some(raw) => {
                let id = ProjectId::new(raw.clone())
                    .map_err(|e| PortError::Validation(e.to_string()))?;
                Ok(McpServerScope::Project(id))
            }
        }
    }
}

/// Ensures the project exists when the scope is project-scoped.
pub async fn validate_project_for_scope(
    projects: &dyn ProjectRepository,
    scope: &McpServerScope,
) -> Result<(), PortError> {
    match scope {
        McpServerScope::Global => Ok(()),
        McpServerScope::Project(id) => match projects.find_by_id(id).await? {
            None => Err(PortError::Validation("project not found".into())),
            Some(_) => Ok(()),
        },
    }
}
