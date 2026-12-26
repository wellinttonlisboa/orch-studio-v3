//! [`ListJournalEntriesHandler`].

use super::output::ListJournalEntriesOutput;
use super::query::ListJournalEntriesQuery;
use crate::journal::ports::{JournalEntryRepository, JournalListCriteria};
use crate::shared::ports::PortError;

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
        let actor_kind = query.parse_actor_kind().map_err(PortError::Validation)?;
        let sources = query.parse_sources().map_err(PortError::Validation)?;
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
