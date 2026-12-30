//! Materialize the effective registry set into the project.

use crate::registry::registry_workspace::RegistryWorkspace;
use crate::shared::ports::PortError;

/// Materialize a project.
pub struct MaterializeRegistryQuery {
    /// Project id.
    pub project_id: String,
}

/// Writes `.claude/`, `.cursor/rules`, and the AGENTS.md section.
pub struct MaterializeRegistryHandler<'a> {
    workspace: &'a RegistryWorkspace,
}

impl<'a> MaterializeRegistryHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(workspace: &'a RegistryWorkspace) -> Self {
        Self { workspace }
    }

    /// Materializes the effective set.
    pub async fn handle(&self, query: MaterializeRegistryQuery) -> Result<(), PortError> {
        let project_id = self.workspace.require_project(&query.project_id).await?;
        let [skills, rules, hooks, workflows, profiles] =
            self.workspace.effective(&project_id).await?;
        let mut items = skills;
        items.extend(rules);
        items.extend(hooks);
        items.extend(workflows);
        items.extend(profiles);
        self.workspace.materializer.materialize(&project_id, &items).await
    }
}
