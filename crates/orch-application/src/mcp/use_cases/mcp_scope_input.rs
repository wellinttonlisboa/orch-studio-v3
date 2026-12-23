//! Shared scope resolution for MCP commands.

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
