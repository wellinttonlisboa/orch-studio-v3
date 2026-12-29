//! [`Project`] aggregate root.

use super::display_name::DisplayName;
use super::error::ProjectError;
use super::project_catalog_fields::ProjectCatalogFields;
use super::project_id::ProjectId;
use super::project_path::ProjectPath;

/// Registered workspace project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    id: ProjectId,
    display_name: DisplayName,
    path: ProjectPath,
    catalog: ProjectCatalogFields,
}

impl Project {
    /// Creates a project when all invariants hold.
    pub fn new(
        id: ProjectId,
        display_name: DisplayName,
        path: ProjectPath,
        catalog: ProjectCatalogFields,
    ) -> Result<Self, ProjectError> {
        Ok(Self { id, display_name, path, catalog })
    }

    /// Creates a project with default catalog metadata.
    pub fn with_default_catalog(
        id: ProjectId,
        display_name: DisplayName,
        path: ProjectPath,
    ) -> Result<Self, ProjectError> {
        Self::new(id, display_name, path, ProjectCatalogFields::default())
    }

    /// Project identifier.
    #[must_use]
    pub fn id(&self) -> &ProjectId {
        &self.id
    }

    /// Display label.
    #[must_use]
    pub fn display_name(&self) -> &DisplayName {
        &self.display_name
    }

    /// Workspace root path.
    #[must_use]
    pub fn path(&self) -> &ProjectPath {
        &self.path
    }

    /// Catalog metadata.
    #[must_use]
    pub fn catalog(&self) -> &ProjectCatalogFields {
        &self.catalog
    }

    /// Gives it another name. Its folder keeps its own.
    #[must_use]
    pub fn renamed(self, display_name: DisplayName) -> Self {
        Self { display_name, ..self }
    }

    /// Follows its folder to another place.
    #[must_use]
    pub fn moved_to(self, path: ProjectPath) -> Self {
        Self { path, ..self }
    }

    /// Replaces catalog metadata.
    #[must_use]
    pub fn with_catalog(self, catalog: ProjectCatalogFields) -> Self {
        Self { catalog, ..self }
    }
}
