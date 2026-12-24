//! [`ProjectCatalogFields`] persisted catalog metadata.

use super::project_health_status::ProjectHealthStatus;
use super::project_kind::ProjectKind;

/// Extra registry metadata for scalable project catalogs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectCatalogFields {
    favorite: bool,
    last_opened_at: Option<String>,
    stack_tags: Vec<String>,
    kind: ProjectKind,
    health_status: ProjectHealthStatus,
}

impl Default for ProjectCatalogFields {
    fn default() -> Self {
        Self {
            favorite: false,
            last_opened_at: None,
            stack_tags: Vec::new(),
            kind: ProjectKind::default(),
            health_status: ProjectHealthStatus::default(),
        }
    }
}

impl ProjectCatalogFields {
    /// Full catalog state.
    #[must_use]
    pub fn new(
        favorite: bool,
        last_opened_at: Option<String>,
        stack_tags: Vec<String>,
        kind: ProjectKind,
        health_status: ProjectHealthStatus,
    ) -> Self {
        Self {
            favorite,
            last_opened_at,
            stack_tags,
            kind,
            health_status,
        }
    }

    /// Favorite flag.
    #[must_use]
    pub const fn favorite(&self) -> bool {
        self.favorite
    }

    /// Last activation timestamp (RFC3339 UTC).
    #[must_use]
    pub fn last_opened_at(&self) -> Option<&str> {
        self.last_opened_at.as_deref()
    }

    /// Detected or saved stack tags (e.g. `rust`, `typescript`).
    #[must_use]
    pub fn stack_tags(&self) -> &[String] {
        &self.stack_tags
    }

    /// Catalog kind.
    #[must_use]
    pub const fn kind(&self) -> ProjectKind {
        self.kind
    }

    /// Lightweight health marker for list rendering.
    #[must_use]
    pub const fn health_status(&self) -> ProjectHealthStatus {
        self.health_status
    }

    /// Returns a copy with the favorite flag updated.
    #[must_use]
    pub fn with_favorite(self, favorite: bool) -> Self {
        Self { favorite, ..self }
    }

    /// Returns a copy with `last_opened_at` updated.
    #[must_use]
    pub fn with_last_opened_at(self, timestamp: String) -> Self {
        Self {
            last_opened_at: Some(timestamp),
            ..self
        }
    }

    /// Returns a copy with stack tags replaced.
    #[must_use]
    pub fn with_stack_tags(self, stack_tags: Vec<String>) -> Self {
        Self { stack_tags, ..self }
    }

    /// Returns a copy with catalog kind updated.
    #[must_use]
    pub fn with_kind(self, kind: ProjectKind) -> Self {
        Self { kind, ..self }
    }

    /// Returns a copy with health status updated.
    #[must_use]
    pub fn with_health_status(self, health_status: ProjectHealthStatus) -> Self {
        Self { health_status, ..self }
    }
}