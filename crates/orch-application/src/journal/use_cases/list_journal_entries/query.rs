//! List journal entries query.

use orch_domain::{JournalActorKind, JournalSortOrder, JournalSource, UsageWindow};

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
    /// Agent profile id filter.
    pub agent_profile_id: Option<String>,
    /// Journey stage filter token.
    pub stage: Option<String>,
    /// Rolling window token (`7d` | `14d` | `30d`) mapped to `created_after`.
    pub window: Option<String>,
    /// Anchor Unix ms for window filtering (defaults to "now" at the edge).
    pub now_unix_ms: Option<i64>,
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

    pub(crate) fn created_after_unix_ms(&self) -> Option<i64> {
        let token = self.window.as_deref()?;
        let window = UsageWindow::parse(token)?;
        let now = self.now_unix_ms?;
        let day_ms = 86_400_000_i64;
        let span = i64::from(window.day_count()) * day_ms;
        Some(now.saturating_sub(span))
    }
}
