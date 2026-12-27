//! List journal entries use case.

use crate::journal::ports::{JournalEntryRepository, JournalListCriteria};
use crate::shared::ports::PortError;
use orch_domain::{JournalActorKind, JournalEntry, JournalSortOrder, JournalSource, UsageWindow};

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
    pub(crate) fn parse_actor_kind(&self) -> Result<Option<JournalActorKind>, PortError> {
        self.actor_kind.as_deref().map_or(Ok(None), |raw| {
            JournalActorKind::parse(raw)
                .ok_or_else(|| PortError::invalid("request.invalid_value", raw))
                .map(Some)
        })
    }

    pub(crate) fn parse_sources(&self) -> Result<Vec<JournalSource>, PortError> {
        self.sources
            .iter()
            .map(|raw| {
                JournalSource::parse(raw)
                    .ok_or_else(|| PortError::invalid("request.invalid_value", raw))
            })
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

/// Page of journal rows.
pub struct ListJournalEntriesOutput {
    /// Matching entries.
    pub entries: Vec<JournalEntry>,
    /// Total rows matching filters (before pagination).
    pub total: usize,
}

const DEFAULT_LIMIT: usize = 50;
const MAX_LIMIT: usize = 200;

/// Lists journal rows with filters.
pub struct ListJournalEntriesHandler<'a> {
    repo: &'a dyn JournalEntryRepository,
}

impl<'a> ListJournalEntriesHandler<'a> {
    /// Creates a handler backed by `repo`.
    #[must_use]
    pub const fn new(repo: &'a dyn JournalEntryRepository) -> Self {
        Self { repo }
    }

    /// Returns journal rows matching the query filters.
    pub async fn handle(
        &self,
        query: ListJournalEntriesQuery,
    ) -> Result<ListJournalEntriesOutput, PortError> {
        let actor_kind = query.parse_actor_kind()?;
        let sources = query.parse_sources()?;
        let limit = query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
        let offset = query.offset.unwrap_or(0);
        let sort = query.parse_sort();
        let created_after_unix_ms = query.created_after_unix_ms();
        let criteria = JournalListCriteria {
            search: query.search,
            project_ids: query.project_ids,
            card_ids: query.card_ids,
            actor_kind,
            sources,
            cli_provider: query.cli_provider,
            agent_profile_id: query.agent_profile_id,
            stage: query.stage,
            created_after_unix_ms,
            sort,
            limit,
            offset,
        };
        let page = self.repo.list(&criteria).await?;
        Ok(ListJournalEntriesOutput { entries: page.entries, total: page.total })
    }
}
