//! Tauri commands for listing and fetching terminal journal entries.

use orch_application::journal::use_cases::get_journal_entry::{
    GetJournalEntryHandler, GetJournalEntryQuery,
};
use orch_application::journal::use_cases::list_journal_entries::{
    ListJournalEntriesHandler, ListJournalEntriesQuery,
};
use orch_contracts::journal::{JournalEntryDto, ListJournalEntriesRequest};

use super::{AppRuntime, CommandError};

/// Lists journal entries matching the request filters.
#[tauri::command]
pub async fn list_journal_entries(
    state: tauri::State<'_, AppRuntime>,
    request: ListJournalEntriesRequest,
) -> Result<Vec<JournalEntryDto>, CommandError> {
    let handler = ListJournalEntriesHandler::new(state.0.journal_entries());
    let out = handler
        .handle(ListJournalEntriesQuery {
            search: request.search,
            project_ids: request.project_ids,
            card_ids: request.card_ids,
            actor_kind: request.actor_kind,
            sources: request.sources,
            cli_provider: request.cli_provider,
            sort: request.sort,
            limit: request.limit,
            offset: request.offset,
        })
        .await
        .map_err(CommandError::port)?;
    Ok(out.entries.into_iter().map(Into::into).collect())
}

/// Returns one journal entry by id, or a not-found port error.
#[tauri::command]
pub async fn get_journal_entry(
    state: tauri::State<'_, AppRuntime>,
    entry_id: String,
) -> Result<JournalEntryDto, CommandError> {
    let handler = GetJournalEntryHandler::new(state.0.journal_entries());
    let out =
        handler.handle(GetJournalEntryQuery { entry_id }).await.map_err(CommandError::port)?;
    Ok(JournalEntryDto::from(out.entry))
}
