use application::usage::ports::CliHistoryStatus;
use domain::CliHistoryPermission;
use serde::Serialize;
use specta::Type;

use super::AccountReadingDto;

/// What was read of the history of the CLIs.
#[derive(Debug, Clone, Serialize, Type)]
pub struct CliHistoryDto {
    /// `not_asked`, `allowed` or `refused`.
    pub permission: String,
    /// What is new is being read: the next report has it.
    pub reading: bool,
    /// Sessions that have been read.
    pub sessions: u32,
    /// End of the last reading since the app opened.
    #[specta(type = Option<f64>)]
    pub read_at_unix_ms: Option<u64>,
    /// Accounts of the installed CLIs that are read.
    pub accounts: Vec<AccountReadingDto>,
}

impl CliHistoryDto {
    /// The answer of the person, and how the reading is.
    #[must_use]
    pub fn new(permission: CliHistoryPermission, status: CliHistoryStatus) -> Self {
        Self {
            permission: permission.as_str().to_owned(),
            reading: status.reading,
            sessions: status.sessions,
            read_at_unix_ms: status.read_at_unix_ms,
            accounts: status.accounts.into_iter().map(AccountReadingDto::from).collect(),
        }
    }
}
