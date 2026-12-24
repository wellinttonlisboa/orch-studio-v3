//! [`JournalListCriteria`] for repository queries.

use orch_domain::{JournalActorKind, JournalSortOrder, JournalSource};

/// Filter and pagination for journal list reads.
#[derive(Debug, Clone, Default)]
pub struct JournalListCriteria {
    /// Case-insensitive substring match.
    pub search: Option<String>,
    /// Limit to these project ids when non-empty.
    pub project_ids: Vec<String>,
    /// Limit to these card ids when non-empty.
    pub card_ids: Vec<String>,
    /// Actor filter.
    pub actor_kind: Option<JournalActorKind>,
    /// Source filter when non-empty.
    pub sources: Vec<JournalSource>,
    /// CLI provider token filter.
    pub cli_provider: Option<String>,
    /// Sort order.
    pub sort: JournalSortOrder,
    /// Page size (clamped by handler).
    pub limit: usize,
    /// Offset for pagination.
    pub offset: usize,
}
