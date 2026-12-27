//! [`WorkspaceSearchHit`] — one typed search result from the read model.

use super::search_hit_kind::SearchHitKind;
use crate::project::ProjectId;

/// Single match returned by [`crate::read_model`] search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceSearchHit {
    project_id: ProjectId,
    entity_id: String,
    kind: SearchHitKind,
    title: String,
    snippet: String,
    updated_at_unix_ms: i64,
}

impl WorkspaceSearchHit {
    /// Constructs a validated hit.
    pub fn new(
        project_id: ProjectId,
        entity_id: impl Into<String>,
        kind: SearchHitKind,
        title: impl Into<String>,
        snippet: impl Into<String>,
        updated_at_unix_ms: i64,
    ) -> Self {
        Self {
            project_id,
            entity_id: entity_id.into(),
            kind,
            title: title.into(),
            snippet: snippet.into(),
            updated_at_unix_ms,
        }
    }

    /// Owning project id.
    #[must_use]
    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }

    /// Entity id within the project (card id, sprint id, slug, etc.).
    #[must_use]
    pub fn entity_id(&self) -> &str {
        &self.entity_id
    }

    /// Hit category.
    #[must_use]
    pub const fn kind(&self) -> SearchHitKind {
        self.kind
    }

    /// Primary label for UI.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Short excerpt for palette display.
    #[must_use]
    pub fn snippet(&self) -> &str {
        &self.snippet
    }

    /// Last indexed update time (Unix ms).
    #[must_use]
    pub const fn updated_at_unix_ms(&self) -> i64 {
        self.updated_at_unix_ms
    }
}
