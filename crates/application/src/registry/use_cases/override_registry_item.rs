//! Override a registry item locally.

use domain::{ItemKind, ItemOrigin, ItemSlug, ItemVersion, RegistryItem};

use crate::registry::registry_workspace::RegistryWorkspace;
use crate::shared::ports::PortError;

/// Create or edit a local override.
pub struct OverrideRegistryItemQuery {
    /// Project id.
    pub project_id: String,
    /// Item kind.
    pub kind: String,
    /// Item slug.
    pub slug: String,
    /// Optional new description.
    pub description: Option<String>,
    /// Optional new body.
    pub body: Option<String>,
}

/// Copies the effective item into the project, then applies edits.
pub struct OverrideRegistryItemHandler<'a> {
    workspace: &'a RegistryWorkspace,
}

impl<'a> OverrideRegistryItemHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(workspace: &'a RegistryWorkspace) -> Self {
        Self { workspace }
    }

    /// Writes the override.
    pub async fn handle(
        &self,
        query: OverrideRegistryItemQuery,
    ) -> Result<RegistryItem, PortError> {
        let project_id = self.workspace.require_project(&query.project_id).await?;
        let kind = ItemKind::parse(&query.kind).map_err(PortError::rejected)?;
        let slug = ItemSlug::new(query.slug).map_err(PortError::rejected)?;
        let effective = self.workspace.effective(&project_id).await?;
        let index = ItemKind::all().iter().position(|own| *own == kind).unwrap_or(0);
        let current = effective[index]
            .iter()
            .find(|own| own.item().slug() == &slug)
            .ok_or_else(|| PortError::missing("registry.item_not_found", slug.as_str()))?;
        let description =
            query.description.unwrap_or_else(|| current.item().description().to_owned());
        let body = query.body.unwrap_or_else(|| current.item().body().to_owned());
        let version =
            ItemVersion::new(current.item().version().as_str()).map_err(PortError::rejected)?;
        let mut item =
            RegistryItem::new(kind, slug, version, description, body, ItemOrigin::Project);
        if let (Some(command), Some(hash)) =
            (current.item().executable(), current.item().content_hash())
        {
            item = item.with_executable(command, hash.clone());
        }
        self.workspace.overrides.save(&project_id, &item).await?;
        Ok(item)
    }
}
