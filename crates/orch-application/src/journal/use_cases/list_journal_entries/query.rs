//! List journal entries query.

use orch_domain::{JournalActorKind, JournalSortOrder, JournalSource};

/// Filters for listing journal rows.
pub struct ListJournalEntriesQuery {
    /// Search substring.
    pub search: Option<String>,
    /// Project id filters.
    pub project_ids: Vec<String>,
    /// Card id filters.
    pub card_ids: Vec<String>,
    /// Actor kind filter token.
    pub actor_kind: Option<String>,
    /// Source tokens.
    pub sources: Vec<String>,
    /// CLI provider filter.
    pub cli_provider: Option<String>,
    /// Sort token.
    pub sort: Option<String>,
    /// Page size.
    pub limit: Option<usize>,
    /// Offset.
    pub offset: Option<usize>,
}

impl ListJournalEntriesQuery {
    pub(crate) fn parse_actor_kind(&self) -> Result<Option<JournalActorKind>, String> {
        self.actor_kind.as_deref().map_or(Ok(None), |raw| {
            JournalActorKind::parse(raw)
                .ok_or_else(|| format!("invalid actor_kind: {raw}"))
                .map(Some)
        })
    }

    pub(crate) fn parse_sources(&self) -> Result<Vec<JournalSource>, String> {
        self.sources
            .iter()
            .map(|raw| JournalSource::parse(raw).ok_or_else(|| format!("invalid source: {raw}")))
            .collect()
    }

    pub(crate) fn parse_sort(&self) -> JournalSortOrder {
        self.sort.as_deref().and_then(JournalSortOrder::parse).unwrap_or(JournalSortOrder::Recent)
    }
}
