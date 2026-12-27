//! Journal command journal transport types (HTTP and Tauri).

mod journal_entry_dto;
mod list_journal_entries_request;

/// Full journal row for list/detail IPC and REST responses.
pub use journal_entry_dto::JournalEntryDto;
/// Query filters for listing journal entries.
pub use list_journal_entries_request::ListJournalEntriesRequest;
