//! [`ProjectCatalogFields`] persisted catalog metadata.

use super::project_health_status::ProjectHealthStatus;
use super::project_icon::ProjectIcon;
use super::project_kind::ProjectKind;

/// Extra registry metadata for scalable project catalogs.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProjectCatalogFields {
    favorite: bool,
    last_opened_at: Option<String>,
    stack_tags: Vec<String>,
    kind: ProjectKind,
    health_status: ProjectHealthStatus,
    icon: Option<ProjectIcon>,
    archived_at_unix_ms: Option<i64>,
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
            icon: None,
            archived_at_unix_ms: None,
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

    /// The icon that the person chose. Without one, the screen makes it from the name.
    #[must_use]
    pub const fn icon(&self) -> Option<&ProjectIcon> {
        self.icon.as_ref()
    }

    /// When the project was put away. Nothing of it is lost, and nothing happens in it.
    #[must_use]
    pub const fn archived_at_unix_ms(&self) -> Option<i64> {
        self.archived_at_unix_ms
    }

    /// Whether the project was put away.
    #[must_use]
    pub const fn is_archived(&self) -> bool {
        self.archived_at_unix_ms.is_some()
    }

    /// Returns a copy with another icon.
    #[must_use]
    pub fn with_icon(self, icon: Option<ProjectIcon>) -> Self {
        Self { icon, ..self }
    }

    /// Returns a copy that is put away since a moment, or that is back.
    #[must_use]
    pub fn with_archived_at(self, archived_at_unix_ms: Option<i64>) -> Self {
        Self { archived_at_unix_ms, ..self }
    }

    /// Returns a copy with the favorite flag updated.
    #[must_use]
    pub fn with_favorite(self, favorite: bool) -> Self {
        Self { favorite, ..self }
    }

    /// Returns a copy with `last_opened_at` updated.
    #[must_use]
    pub fn with_last_opened_at(self, timestamp: String) -> Self {
        Self { last_opened_at: Some(timestamp), ..self }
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
